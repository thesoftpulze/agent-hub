use std::process::Stdio;
use std::time::Duration;

use rustix::process::{Pid, Signal, kill_process};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

use super::{Event, EventStream};
use crate::{Error, Result};

const STOP_TIMEOUT: Duration = Duration::from_secs(5);

/// Runs one turn: passes `message` on stdin and turns each line of output into events.
pub fn run(
    mut command: Command,
    message: &str,
    parse: impl FnMut(&str) -> Vec<Event> + Send + 'static,
) -> Result<EventStream> {
    let program = program(&command);
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(start_error(&command))?;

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
            last = follow(&mut child, &program, &message, parse, &events) => {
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
async fn stop(child: &mut Child) {
    let pid = child.id().and_then(|id| Pid::from_raw(id.try_into().ok()?));
    if let Some(pid) = pid {
        let _ = kill_process(pid, Signal::TERM);
    }
    if tokio::time::timeout(STOP_TIMEOUT, child.wait())
        .await
        .is_err()
    {
        let _ = child.kill().await;
    }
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

    let input = async move {
        // Fails only if the runtime exits early, which is reported through its exit status.
        let _ = stdin.write_all(message.as_bytes()).await;
    };
    let diagnostics = async {
        let mut bytes = Vec::new();
        let _ = stderr.read_to_end(&mut bytes).await;
        String::from_utf8_lossy(&bytes).trim().to_owned()
    };
    let output = async {
        let mut lines = BufReader::new(stdout).lines();
        let mut failure = None;
        while let Ok(Some(line)) = lines.next_line().await {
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

    let ((), diagnostics, failure) = tokio::join!(input, diagnostics, output);
    match (child.wait().await, failure) {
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
