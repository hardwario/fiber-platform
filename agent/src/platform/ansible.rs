//! One run of `ansible-playbook`: its output is read as it comes, so that the log can be followed
//! and a download that takes long shows while it runs (`docs/provisioning.md`, "How an apply
//! runs").

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// A task that downloads has a name that starts with this; the rest of the name says what.
const DOWNLOAD: &str = "Download: ";
/// A download is shown when it takes longer than this.
const SHOWN_AFTER: Duration = Duration::from_secs(2);
const MINUTE: Duration = Duration::from_secs(60);
/// The reason of a command that was killed, by `timeout --signal=KILL` at its limit.
const STOPPED: &str = "stopped before it was done";
/// The exit codes Ansible reports for one: `timeout` ends with the signal it sends, which is -9, and 137
/// when `runuser` is in between (tried on a FIBER, 2026-12-30).
const KILLED: [i64; 2] = [-9, 137];

/// A download that is under way.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Download {
    pub what: String,
    /// The full minutes it has taken so far.
    pub minutes: u64,
}

impl Download {
    /// `downloading Node-RED 5.0.12`, and from the first minute on for how long.
    pub fn words(&self) -> String {
        match self.minutes {
            0 => format!("downloading {}", self.what),
            n => format!("downloading {} ({n} min)", self.what),
        }
    }
}

/// How a run ended.
pub struct Ended {
    pub status: ExitStatus,
    pub changes: Option<u32>,
    /// Why it failed, when it did.
    pub message: Option<String>,
}

/// Runs the command to its end. What it prints goes to `log` as it comes. `show` is called with a
/// download that lasts, again at each of its minutes, and with none when it is over.
pub fn run(
    command: &mut Command,
    log: &mut Option<File>,
    show: &dyn Fn(Option<Download>),
) -> std::io::Result<Ended> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (sender, lines) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        send_lines(stdout, false, sender.clone());
    }
    if let Some(stderr) = child.stderr.take() {
        send_lines(stderr, true, sender.clone());
    }
    drop(sender);

    let (mut stdout, mut stderr) = (String::new(), String::new());
    let mut downloads = Downloads::default();
    loop {
        let next = match downloads.wait(Instant::now()) {
            Some(wait) => lines.recv_timeout(wait),
            None => lines.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match next {
            Ok((is_error, line)) => {
                if let Some(log) = log {
                    let _ = log.write_all(line.as_bytes());
                }
                if is_error {
                    stderr.push_str(&line);
                } else {
                    if downloads.line(&line, Instant::now()) {
                        show(None);
                    }
                    stdout.push_str(&line);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if let Some(download) = downloads.due(Instant::now()) {
            show(Some(download));
        }
    }
    let status = child.wait()?;
    let message = (!status.success()).then(|| {
        let reason = failure_in(&stdout)
            .or_else(|| stderr.lines().find(|l| !l.trim().is_empty()).map(str::to_owned))
            .unwrap_or_else(|| format!("ansible-playbook ended with {status}"));
        match downloads.failed {
            Some((what, took)) => download_failed(&what, took, &reason),
            None => reason,
        }
    });
    Ok(Ended {
        status,
        changes: changes_in(&stdout),
        message,
    })
}

/// Sends each line of a pipe, with its end, until the pipe closes.
fn send_lines(pipe: impl Read + Send + 'static, is_error: bool, sender: mpsc::Sender<(bool, String)>) {
    std::thread::spawn(move || {
        let mut pipe = BufReader::new(pipe);
        let mut line = Vec::new();
        while pipe.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            if sender
                .send((is_error, String::from_utf8_lossy(&line).into_owned()))
                .is_err()
            {
                return;
            }
            line.clear();
        }
    });
}

/// The download under way, as the output of a run tells it.
#[derive(Default)]
struct Downloads {
    /// What is downloaded, since when, and the minutes last shown.
    now: Option<(String, Instant, Option<u64>)>,
    /// What the first task that failed was downloading, and for how long.
    failed: Option<(String, Duration)>,
    any_failed: bool,
}

impl Downloads {
    /// Takes a line of the output; true when a download that was shown is over.
    fn line(&mut self, line: &str, at: Instant) -> bool {
        if is_failure(line) && !self.any_failed {
            self.any_failed = true;
            self.failed = self
                .now
                .as_ref()
                .map(|(what, since, _)| (what.clone(), at.saturating_duration_since(*since)));
        }
        let begins = ["TASK [", "RUNNING HANDLER [", "PLAY "]
            .iter()
            .any(|b| line.starts_with(b));
        if !begins {
            return false;
        }
        let before = self.now.take();
        self.now = download_in(line).map(|what| (what.to_owned(), at, None));
        before.is_some_and(|(_, _, shown)| shown.is_some())
    }

    /// How long until there is something to show; none when nothing is downloaded.
    fn wait(&self, at: Instant) -> Option<Duration> {
        let (_, since, shown) = self.now.as_ref()?;
        let due = match shown {
            None => SHOWN_AFTER,
            Some(minutes) => MINUTE.saturating_mul(u32::try_from(minutes + 1).unwrap_or(u32::MAX)),
        };
        Some(due.saturating_sub(at.saturating_duration_since(*since)))
    }

    /// The download, when it is time to show it (again).
    fn due(&mut self, at: Instant) -> Option<Download> {
        if self.wait(at)? > Duration::ZERO {
            return None;
        }
        let (what, since, shown) = self.now.as_mut()?;
        let minutes = at.saturating_duration_since(*since).as_secs() / 60;
        *shown = Some(minutes);
        Some(Download {
            what: what.clone(),
            minutes,
        })
    }
}

/// What a task downloads, by the line Ansible prints as it begins:
/// `TASK [node_red : Download: Node-RED 5.0.12] ****`.
fn download_in(line: &str) -> Option<&str> {
    let name = line.strip_prefix("TASK [")?;
    let name = &name[..name.rfind(']')?];
    let name = name.split_once(" : ").map_or(name, |(_role, name)| name);
    name.strip_prefix(DOWNLOAD).filter(|what| !what.trim().is_empty())
}

/// The message of a download that failed.
fn download_failed(what: &str, took: Duration, reason: &str) -> String {
    match (took.as_secs() / 60, reason) {
        (minutes, STOPPED) if minutes > 0 => {
            format!("downloading {what}: stopped after {minutes} min, before it was done")
        }
        _ => format!("downloading {what}: {reason}"),
    }
}

/// The number of changes in the recap line of `ansible-playbook`:
/// `localhost : ok=5 changed=2 unreachable=0 failed=0 ...`.
fn changes_in(output: &str) -> Option<u32> {
    output
        .lines()
        .rev()
        .find(|l| l.contains(" ok=") && l.contains(" changed="))
        .and_then(|line| {
            let rest = &line[line.find("changed=")? + "changed=".len()..];
            rest.split_whitespace().next()?.parse().ok()
        })
}

fn is_failure(line: &str) -> bool {
    line.contains("FAILED!") || line.starts_with("fatal:")
}

/// The reason of the first failed task: the `msg` of `fatal: [localhost]: FAILED! => {...}`. For a
/// command, whose `msg` says only that it failed, the first line of what it printed as its error,
/// npm's warnings left out.
fn failure_in(output: &str) -> Option<String> {
    let line = output.lines().find(|l| is_failure(l))?;
    let result = line
        .find("=> ")
        .and_then(|i| serde_json::from_str::<serde_json::Value>(&line[i + 3..]).ok())
        .unwrap_or_default();
    let text = |key: &str| result.get(key).and_then(|v| v.as_str());
    let message = match text("msg") {
        Some("non-zero return code") => match result.get("rc").and_then(serde_json::Value::as_i64) {
            Some(rc) if KILLED.contains(&rc) => STOPPED,
            _ => text("stderr")
                .and_then(|e| {
                    e.lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with("npm warn"))
                })
                .unwrap_or("non-zero return code"),
        },
        Some(message) => message,
        None => line.trim(),
    };
    Some(
        message
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(300)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn what_ansible_prints() {
        let out = "PLAY RECAP ****\nlocalhost                  : ok=7    changed=3    unreachable=0    \
                   failed=0    skipped=1    rescued=0    ignored=0\n";
        assert_eq!(changes_in(out), Some(3));
        assert_eq!(changes_in("nothing here"), None);
        let failed = "TASK [x] ***\nfatal: [localhost]: FAILED! => {\"changed\": false, \"msg\": \"No package matching 'x' is available\"}\n";
        assert_eq!(
            failure_in(failed).as_deref(),
            Some("No package matching 'x' is available")
        );
        assert_eq!(
            failure_in("fatal: [localhost]: something odd").as_deref(),
            Some("fatal: [localhost]: something odd")
        );
    }

    #[test]
    fn why_a_command_failed() {
        let failed = |rc: i32, stderr: &str| {
            let result = serde_json::json!({"changed": true, "msg": "non-zero return code", "rc": rc,
                                            "stderr": stderr});
            failure_in(&format!("fatal: [localhost]: FAILED! => {result}\n")).unwrap()
        };
        assert_eq!(
            failed(
                1,
                "npm warn deprecated x\nnpm error code ENOTFOUND\nnpm error errno"
            ),
            "npm error code ENOTFOUND"
        );
        assert_eq!(failed(1, ""), "non-zero return code");
        assert_eq!(failed(137, "Killed"), STOPPED);
        assert_eq!(failed(-9, ""), STOPPED);
    }

    #[test]
    fn what_a_task_downloads() {
        for (line, what) in [
            (
                "TASK [node_red : Download: Node-RED 5.0.12] ****\n",
                Some("Node-RED 5.0.12"),
            ),
            (
                "TASK [Download: mosquitto, mosquitto-clients] **\n",
                Some("mosquitto, mosquitto-clients"),
            ),
            // Nothing to install: the task has no more to say, and is skipped.
            ("TASK [common : Download: ] ****\n", None),
            ("TASK [node_red : Its directory] ****\n", None),
            ("ok: [localhost]\n", None),
        ] {
            assert_eq!(download_in(line), what, "{line}");
        }
    }

    #[test]
    fn a_download_is_shown_when_it_lasts() {
        let start = Instant::now();
        let at = |secs: u64| start + Duration::from_secs(secs);
        let mut downloads = Downloads::default();
        assert_eq!(downloads.wait(at(0)), None);
        assert!(!downloads.line("TASK [node_red : Download: Node-RED 5.0.12] **\n", at(0)));
        assert_eq!(downloads.wait(at(0)), Some(SHOWN_AFTER));
        assert_eq!(downloads.due(at(1)), None);
        let shown = |minutes| {
            Some(Download {
                what: "Node-RED 5.0.12".into(),
                minutes,
            })
        };
        assert_eq!(downloads.due(at(2)), shown(0));
        // Not again before its first minute is full.
        assert_eq!(downloads.due(at(3)), None);
        assert_eq!(downloads.wait(at(10)), Some(Duration::from_secs(50)));
        assert_eq!(downloads.due(at(60)), shown(1));
        assert_eq!(downloads.due(at(12 * 60 + 5)), shown(12));
        // Its own result does not end it, the next task does.
        assert!(!downloads.line("changed: [localhost]\n", at(800)));
        assert!(downloads.line("TASK [node_red : Its directory] **\n", at(800)));
        assert_eq!(downloads.wait(at(800)), None);
        // A short one was never shown, so there is nothing to take away.
        assert!(!downloads.line("TASK [common : Download: nodejs] **\n", at(900)));
        assert!(!downloads.line("PLAY RECAP ****\n", at(901)));
        assert_eq!(downloads.failed, None);
    }

    #[test]
    fn the_words_of_a_download() {
        let mut download = Download {
            what: "Node-RED 5.0.12".into(),
            minutes: 0,
        };
        assert_eq!(download.words(), "downloading Node-RED 5.0.12");
        download.minutes = 12;
        assert_eq!(download.words(), "downloading Node-RED 5.0.12 (12 min)");
        assert_eq!(
            download_failed("x 1", Duration::from_secs(3601), STOPPED),
            "downloading x 1: stopped after 60 min, before it was done"
        );
        assert_eq!(
            download_failed("x 1", Duration::from_secs(3601), "npm error code ENOTFOUND"),
            "downloading x 1: npm error code ENOTFOUND"
        );
        assert_eq!(
            download_failed("x 1", Duration::from_secs(9), STOPPED),
            "downloading x 1: stopped before it was done"
        );
    }

    /// A run of a stand-in for Ansible: what was shown, and how it ended.
    fn run_script(script: &str) -> (Vec<Option<String>>, Ended, String) {
        let dir = crate::testdir::TestDir::new("ansible-run");
        let path = dir.path().join("log");
        let mut log = Some(File::create(&path).unwrap());
        let shown = RefCell::new(Vec::new());
        let ended = run(Command::new("sh").args(["-c", script]), &mut log, &|d| {
            shown.borrow_mut().push(d.map(|d| d.words()));
        })
        .unwrap();
        (shown.into_inner(), ended, std::fs::read_to_string(&path).unwrap())
    }

    #[test]
    fn a_run_that_downloads() {
        let (shown, ended, log) = run_script(
            "echo 'TASK [a : Download: b 1] **'; sleep 2.3; echo 'changed: [localhost]'; \
             echo 'TASK [a : c] **'; echo 'localhost : ok=2 changed=1 failed=0'; printf 'no end'",
        );
        assert_eq!(shown, [Some("downloading b 1".to_owned()), None]);
        assert!(ended.status.success());
        assert_eq!((ended.changes, ended.message), (Some(1), None));
        assert!(
            log.starts_with("TASK [a : Download: b 1] **\n") && log.ends_with("no end"),
            "{log}"
        );
    }

    #[test]
    fn a_run_whose_download_fails() {
        let (shown, ended, log) = run_script(
            r#"echo 'TASK [a : Download: b 1] **'
               echo 'fatal: [localhost]: FAILED! => {"msg": "non-zero return code", "rc": 1, "stderr": "npm error code E1"}'
               echo 'TASK [a : what always runs] **'; echo 'to the log' >&2; exit 2"#,
        );
        assert_eq!(shown, [], "too short to be shown");
        assert_eq!(
            ended.message.as_deref(),
            Some("downloading b 1: npm error code E1")
        );
        assert!(log.contains("to the log\n"));
        // A task that fails after the download is over does not blame it.
        let (_, ended, _) = run_script(
            r#"echo 'TASK [a : Download: b 1] **'; echo 'TASK [a : c] **'
               echo 'fatal: [localhost]: FAILED! => {"msg": "no such file"}'; exit 2"#,
        );
        assert_eq!(ended.message.as_deref(), Some("no such file"));
        // Nothing of Ansible's own: what went wrong before it began.
        let (_, ended, _) = run_script("echo 'ERROR! no playbook' >&2; exit 1");
        assert_eq!(ended.message.as_deref(), Some("ERROR! no playbook"));
    }
}
