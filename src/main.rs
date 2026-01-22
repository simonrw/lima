use iced::{
    Length::Fill,
    Subscription, Task, Theme, stream,
    widget::{button, column, row, scrollable, text},
};
use thiserror::Error as ErrorTrait;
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
}

#[derive(Debug, Clone)]
enum Message {
    Start,
    Stop,
    MachineCreated,
    MachineStarted,
    MachineStopped,
    Error(String),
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
            state.vm_state = VmState::Running;
            Task::none()
        }
        Message::MachineStopped => {
            state.vm_state = VmState::Stopped;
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
    State {
        vm_state: state,
        limactl,
        error: None,
    }
}

fn worker() -> impl iced::futures::Stream<Item = Message> {
    // TODO: connect to the Docker container and stream the logs

    stream::channel(100, async |mut _output| {
        // while let Some(_msg) = rx.recv().await {
        //     let _ = output.send(Message::Tick).await;
        // }
        todo!()
    })
}

fn subscription(state: &State) -> Subscription<Message> {
    tracing::debug!("starting subscription");

    match state.vm_state {
        VmState::Missing | VmState::Stopped => Subscription::none(),
        VmState::Running => Subscription::run(worker),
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
