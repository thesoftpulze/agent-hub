use std::process::Stdio;
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{mpsc, watch};

use super::{Event, EventStream};
use crate::{Error, Result};

const STOP_TIMEOUT: Duration = Duration::from_secs(5);
/// How long output may stay quiet after the runtime has exited. Something it left running
/// can keep the output open forever.
const LAST_OUTPUT: Duration = Duration::from_millis(500);

/// Asks the runtime to stop if the hub exits in the middle of a turn, so it can also stop
/// the commands it started.
struct Running(Child);

impl Running {
    fn ask_to_stop(&self) {
        let pid = self
            .0
            .id()
            .and_then(|id| Pid::from_raw(id.try_into().ok()?));
        if let Some(pid) = pid {
            let _ = kill_process(pid, Signal::TERM);
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.ask_to_stop();
    }
}

/// Runs one turn: passes `message` on stdin and turns each line of output into events.
pub fn run(
    mut command: Command,
    message: &str,
    parse: impl FnMut(&str) -> Vec<Event> + Send + 'static,
) -> Result<EventStream> {
    let program = program(&command);
    let child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(start_error(&command))?;
    let mut child = Running(child);

    let (events, stream) = mpsc::channel(64);
    // A closed stream only ends once this is used or dropped, so after the process.
    let Ok(ending) = events.clone().try_reserve_owned() else {
        unreachable!("the channel is new");
    };
    let message = message.to_owned();
    tokio::spawn(async move {
        tokio::select! {
            () = events.closed() => {
                stop(&mut child).await;
                drop(ending);
            }
            last = follow(&mut child.0, &program, &message, parse, &events) => {
                ending.send(last);
            }
        }
    });
    Ok(stream)
}

/// Runs a short command and returns what it printed, whether or not it succeeded.
pub async fn output(mut command: Command) -> Result<std::process::Output> {
    command
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
        .map_err(start_error(&command))
}

fn program(command: &Command) -> String {
    let program = command.as_std().get_program();
    program.to_string_lossy().into_owned()
}

fn start_error(command: &Command) -> impl FnOnce(std::io::Error) -> Error + use<> {
    let program = program(command);
    move |source| Error::RuntimeStart { program, source }
}

/// Killing a runtime outright would leave the commands it started running.
async fn stop(child: &mut Running) {
    child.ask_to_stop();
    if tokio::time::timeout(STOP_TIMEOUT, child.0.wait())
        .await
        .is_err()
    {
        let _ = child.0.kill().await;
    }
}

/// Resolves once the runtime has exited and `LAST_OUTPUT` has passed since this was called.
async fn quiet_after_exit(mut exited: watch::Receiver<bool>) {
    let _ = exited.wait_for(|exited| *exited).await;
    tokio::time::sleep(LAST_OUTPUT).await;
}

async fn follow(
    child: &mut Child,
    program: &str,
    message: &str,
    mut parse: impl FnMut(&str) -> Vec<Event>,
    events: &mpsc::Sender<Event>,
) -> Event {
    let (Some(mut stdin), Some(stdout), Some(mut stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        unreachable!("all three streams are piped");
    };

    let (exit, exited) = watch::channel(false);
    let status = async {
        let status = child.wait().await;
        let _ = exit.send(true);
        status
    };
    let input = async {
        // Fails only if the runtime exits early, which is reported through its exit status.
        tokio::select! {
            _ = stdin.write_all(message.as_bytes()) => {}
            () = quiet_after_exit(exited.clone()) => {}
        }
        drop(stdin);
    };
    let diagnostics = async {
        let mut bytes = Vec::new();
        loop {
            tokio::select! {
                read = stderr.read_buf(&mut bytes) => if !matches!(read, Ok(1..)) { break },
                () = quiet_after_exit(exited.clone()) => break,
            }
        }
        String::from_utf8_lossy(&bytes).trim().to_owned()
    };
    let output = async {
        let mut lines = BufReader::new(stdout).lines();
        let mut failure = None;
        loop {
            let line = tokio::select! {
                line = lines.next_line() => line,
                () = quiet_after_exit(exited.clone()) => break,
            };
            let Ok(Some(line)) = line else { break };
            for event in parse(&line) {
                if let Event::Error(message) = event {
                    failure = Some(message);
                } else {
                    let _ = events.send(event).await;
                }
            }
        }
        failure
    };

    let (status, (), diagnostics, failure) = tokio::join!(status, input, diagnostics, output);
    match (status, failure) {
        (_, Some(message)) => Event::Error(message),
        (Ok(status), None) if status.success() => Event::Done,
        (Ok(status), None) if diagnostics.is_empty() => {
            Event::Error(format!("{program} failed ({status})"))
        }
        (Ok(status), None) => Event::Error(format!("{program} failed ({status}): {diagnostics}")),
        (Err(error), None) => Event::Error(format!("{program} failed: {error}")),
    }
}

/// Keeps history small when a tool returns a whole file or log.
pub fn shorten(output: &str) -> String {
    const LIMIT: usize = 4000;
    match output.char_indices().nth(LIMIT) {
        Some((end, _)) => format!("{}\n… shortened", &output[..end]),
        None => output.to_owned(),
    }
}
