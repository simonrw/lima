use std::{hash::Hash, sync::Arc, time::Duration};

use iced::{
    Length::Fill,
    Subscription, Task, Theme,
    futures::SinkExt,
    stream,
    widget::{button, column, row, scrollable, text},
};
use thiserror::Error as ErrorTrait;
use tokio::{
    sync::{
        Mutex,
        mpsc::{self, Receiver},
    },
    task::JoinHandle,
};
use tracing::Instrument;

use crate::lima::{CreateArgs, LimaCtl, VmState};

mod lima;

#[derive(Debug, ErrorTrait)]
enum Error {
    #[error("error running limactl command: {0}")]
    LimaError(#[from] lima::Error),
}

#[derive(Debug)]
struct State {
    vm_state: VmState,
    limactl: lima::LimaCtl,
    error: Option<String>,
    tx: mpsc::Sender<()>,
    join_handle: Option<JoinHandle<()>>,
    hash_receiver: HashReceiver<()>,
}

#[derive(Debug, Clone)]
enum Message {
    Start,
    Stop,
    MachineCreated,
    MachineStarted,
    MachineStopped,
    Error(String),
    Tick,
}

async fn create_vm(limactl: LimaCtl) -> Message {
    tracing::debug!("creating vm");
    return Message::MachineCreated;

    let args = CreateArgs {};

    match limactl.create(&args).await.map_err(Error::LimaError) {
        Ok(_) => Message::MachineCreated,
        Err(e) => Message::Error(format!("{e}")),
    }
}

async fn start_vm(limactl: LimaCtl) -> Message {
    tracing::debug!("starting vm");
    return Message::MachineStarted;
    match limactl.start().await.map_err(Error::LimaError) {
        Ok(_) => Message::MachineStarted,
        Err(e) => Message::Error(format!("{e}")),
    }
}

async fn stop_vm(limactl: LimaCtl) -> Message {
    tracing::debug!("stopping vm");
    return Message::MachineStopped;
    match limactl.stop().await.map_err(Error::LimaError) {
        Ok(_) => Message::MachineStopped,
        Err(e) => Message::Error(format!("{e}")),
    }
}

#[tracing::instrument(skip(state))]
fn update(state: &mut State, message: Message) -> Task<Message> {
    tracing::debug!(state_before = ?state, "updating");
    let span = tracing::Span::current();

    let task = match message {
        Message::Error(e) => {
            tracing::error!(error = %e, "An error occurred");
            state.error = Some(e);
            Task::none()
        }
        Message::Start => match state.vm_state {
            VmState::Missing => Task::future(create_vm(state.limactl).instrument(span)),
            VmState::Stopped => Task::future(start_vm(state.limactl).instrument(span)),
            VmState::Running => panic!("programming error: pressing this should not be possible"),
        },
        Message::Stop => Task::future(stop_vm(state.limactl).instrument(span)),
        Message::MachineCreated => Task::future(start_vm(state.limactl).instrument(span)),
        Message::MachineStarted => {
            let tx = state.tx.clone();

            debug_assert!(state.join_handle.is_none());

            let handle = tokio::spawn(async move {
                // TODO: stream logs from Docker
                loop {
                    let _ = tx.send(()).await;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            });

            state.join_handle = Some(handle);

            state.vm_state = VmState::Running;
            Task::none()
        }
        Message::MachineStopped => {
            state.vm_state = VmState::Stopped;
            // Drop the background logs fetcher
            if let Some(handle) = state.join_handle.take() {
                handle.abort();
            }
            Task::none()
        }
        Message::Tick => {
            tracing::debug!("got tick");
            Task::none()
        }
    };
    tracing::debug!(state_after = ?state, "update finished");
    task
}

fn view(state: &State) -> iced::Element<'_, Message> {
    // handle error condition
    if let Some(error) = &state.error {
        return text(error).height(Fill).width(Fill).into();
    }

    let button_row = match state.vm_state {
        VmState::Stopped | VmState::Missing => row![button("Start").on_press(Message::Start)],
        VmState::Running => row![button("Stop").on_press(Message::Stop)],
    }
    .spacing(10)
    .padding(10);

    let log_output = scrollable(text(include_str!("../README.md")))
        .width(Fill)
        .height(Fill);

    column![button_row, log_output]
        .padding(10)
        .spacing(10)
        .into()
}

fn boot() -> State {
    let limactl = LimaCtl::default();
    let state = limactl.get_vm_state().expect("could not get vm state");
    let (tx, rx) = mpsc::channel::<()>(100);

    let h = HashReceiver {
        rx: Arc::new(Mutex::new(rx)),
    };

    State {
        vm_state: state,
        limactl,
        error: None,
        tx,
        hash_receiver: h,
        join_handle: None,
    }
}

#[derive(Debug, Clone)]
struct HashReceiver<T> {
    rx: Arc<Mutex<Receiver<T>>>,
}

impl Hash for HashReceiver<()> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write(b"abc123");
    }
}

fn subscription(state: &State) -> Subscription<Message> {
    match state.vm_state {
        VmState::Missing | VmState::Stopped => Subscription::none(),
        VmState::Running => {
            tracing::debug!("starting subscription");

            let h = state.hash_receiver.clone();
            Subscription::run_with(h, |r| {
                tracing::debug!("subscription worker");
                let rx = Arc::clone(&r.rx);

                stream::channel(100, async move |mut output| {
                    let mut rx = rx.lock().await;
                    while let Some(_msg) = rx.recv().await {
                        let _ = output.send(Message::Tick).await;
                    }
                })
            })
        }
    }
}

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();

    iced::application(boot, update, view)
        .exit_on_close_request(true)
        .subscription(subscription)
        .title("LocalStack Desktop")
        .theme(Theme::CatppuccinMocha)
        .run()
}
