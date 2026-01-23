use std::{
    ffi::{OsStr, OsString},
    io::{Seek, Write},
};

use thiserror::Error as ErrorTrait;
use tokio::io::AsyncReadExt;

#[derive(Debug, ErrorTrait)]
pub enum Error {
    #[error("failed to run shell command: {0}")]
    SpawnFailed(#[from] std::io::Error),

    #[error("command failed with exit code {exit_code} ({message}")]
    CommandFailed { exit_code: i32, message: String },
}

pub type Result<T> = std::result::Result<T, Error>;

static CONFIG_CONTENTS: &str = include_str!("../localstack-config.yaml");
static VM_NAME: &str = "localstack";

/// An async wrapper around the limactl commands
#[derive(Debug, Clone, Copy, Default)]
pub struct LimaCtl {}

pub struct CreateArgs {}

#[derive(Debug)]
pub enum VmState {
    Missing,
    Stopped,
    Running,
}

impl LimaCtl {
    pub fn get_vm_state(&self) -> Result<VmState> {
        let output = std::process::Command::new("limactl")
            .args(["list", "--format", "{{.Name}}:{{.Status}}"])
            .output()
            .map_err(Error::SpawnFailed)?;

        if !output.status.success() {
            let message = String::from_utf8(output.stderr).expect("invalid utf8 in output");
            let exit_code = output.status.code().unwrap();
            return Err(Error::CommandFailed { exit_code, message });
        }

        let stdout = String::from_utf8(output.stdout).expect("invalid utf8 in output");
        for line in stdout.split('\n') {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let (name, status) = line.split_once(':').unwrap();
            if name != VM_NAME {
                continue;
            }

            match status {
                "Stopped" => return Ok(VmState::Stopped),
                "Running" => return Ok(VmState::Running),
                _ => todo!("unhandled vm state: {status}"),
            }
        }

        Ok(VmState::Missing)
    }

    pub async fn start(&self) -> Result<()> {
        self.run_command(["start", VM_NAME, "--tty=false"]).await?;
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        self.run_command(["stop", VM_NAME, "--force", "--tty=false"])
            .await?;
        Ok(())
    }

    pub async fn create(&self, _args: &CreateArgs) -> Result<()> {
        let mut tfile = tempfile::NamedTempFile::new().expect("creating temporary file");
        // TODO: make this async
        write!(&mut tfile, "{}", CONFIG_CONTENTS).expect("writing to temporary file");
        tfile
            .seek(std::io::SeekFrom::Start(0))
            .expect("seeking temporary file");

        let config_path = tfile.path().display();

        tracing::debug!(%config_path, "running create command");

        self.run_command([
            "create",
            &format!("--name={VM_NAME}"),
            "--tty=false",
            &format!("{config_path}"),
        ])
        .await?;
        Ok(())
    }

    async fn run_command<I, S>(&self, args: I) -> Result<()>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let args = {
            let mut foo: Vec<OsString> = Vec::new();
            for arg in args {
                foo.push(arg.as_ref().to_os_string());
            }
            foo
        };

        tracing::debug!(?args, "running limactl command");

        let mut child = tokio::process::Command::new("limactl")
            .args(args)
            .spawn()
            .map_err(Error::SpawnFailed)?;

        let exit_code = child.wait().await.map_err(Error::SpawnFailed)?;
        if !exit_code.success() {
            let message = {
                let mut stderr = child.stderr.take().unwrap();
                let mut contents = String::new();
                stderr.read_to_string(&mut contents).await.unwrap();
                contents
            };

            let exit_code = exit_code.code().unwrap();

            return Err(Error::CommandFailed { exit_code, message });
        }

        Ok(())
    }
}
