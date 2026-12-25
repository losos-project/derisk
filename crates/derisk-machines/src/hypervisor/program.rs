//! Running a program in a machine, through its guest agent.

use base64::{Engine, engine::general_purpose::STANDARD};
use losos_libvirt::ErrorCode;
use serde_json::{Value, json};

use super::Hypervisor;
use crate::{Error, Result};

/// How long a guest-agent call may take before libvirt gives up on it. An
/// agent that is up answers in milliseconds; one that is not (the machine is
/// still booting) would otherwise hold the caller for libvirt's default of
/// several minutes.
const AGENT_TIMEOUT_SECONDS: i32 = 5;

impl Hypervisor {
    /// Whether the machine's guest agent answers yet. A machine that has
    /// just started cannot run programs until it does.
    ///
    /// # Errors
    /// When there is no such machine, or libvirt fails for another reason.
    pub fn agent_ready(&self, name: &str) -> Result<bool> {
        let domain = self.domain(name)?;
        match self.connection.qemu_agent_command(
            &domain,
            r#"{"execute":"guest-ping"}"#,
            AGENT_TIMEOUT_SECONDS,
        ) {
            Ok(_) => Ok(true),
            Err(error)
                if error.is(ErrorCode::AgentUnresponsive)
                    || error.is(ErrorCode::OperationInvalid) =>
            {
                Ok(false)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// Starts `program` in the machine, as root, through its guest agent and returns
    /// the guest's process id for it, without waiting for it to finish.
    ///
    /// # Errors
    /// When there is no such machine, or its agent does not answer or cannot start it.
    pub fn spawn(&self, name: &str, program: &Program) -> Result<u32> {
        // LosOS's guest template has `losos-guest-run` to drop to the guest's user
        // and put the program's windows on the host.
        let mut arguments = json!({
            "path": program.path,
            "arg": program.args,
            "env": program.env,
            "capture-output": program.capture_output,
        });
        if !program.input.is_empty() {
            arguments["input-data"] = STANDARD.encode(&program.input).into();
        }
        let reply = self.agent(
            name,
            &json!({ "execute": "guest-exec", "arguments": arguments }),
        )?;
        reply["pid"]
            .as_u64()
            .and_then(|pid| u32::try_from(pid).ok())
            .ok_or_else(|| Error::Agent {
                name: name.into(),
                reply: reply.to_string(),
            })
    }

    /// How the program [`Hypervisor::spawn`] started as `pid` ended, or
    /// `None` while it still runs.
    ///
    /// # Errors
    /// When the agent does not answer or knows no such process.
    pub fn exit(&self, name: &str, pid: u32) -> Result<Option<Exit>> {
        let reply = self.agent(
            name,
            &json!({ "execute": "guest-exec-status", "arguments": { "pid": pid } }),
        )?;
        Exit::from_status(&reply).map_err(|()| Error::Agent {
            name: name.into(),
            reply: reply.to_string(),
        })
    }

    pub(crate) fn agent(&self, name: &str, command: &Value) -> Result<Value> {
        let domain = self.domain(name)?;
        let reply = self
            .connection
            .qemu_agent_command(&domain, &command.to_string(), AGENT_TIMEOUT_SECONDS)?
            .unwrap_or_default();
        let mut reply: Value = serde_json::from_str(&reply).map_err(|_| Error::Agent {
            name: name.into(),
            reply: reply.clone(),
        })?;
        Ok(reply["return"].take())
    }
}

/// A program to run in a machine.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Program {
    /// Absolute path of the program in the guest. The agent's own `PATH`
    /// is not the guest user's, so a bare name finds whatever it finds.
    pub path: String,
    /// Its arguments, without the program itself.
    pub args: Vec<String>,
    /// `NAME=value` pairs for its environment, which the agent otherwise
    /// gives it empty.
    pub env: Vec<String>,
    /// Keep its output for [`Exit::stdout`] and [`Exit::stderr`]. An app
    /// that runs for hours should not have its output kept in the agent.
    pub capture_output: bool,
    /// What it reads on its standard input; it reads nothing when empty.
    pub input: Vec<u8>,
}

/// How a program run in a machine ended.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Exit {
    /// Its exit code, when it exited.
    pub code: Option<i32>,
    /// The signal that killed it, when one did.
    pub signal: Option<i32>,
    /// What it wrote to its standard output, when that was captured.
    pub stdout: Vec<u8>,
    /// What it wrote to its standard error, when that was captured.
    pub stderr: Vec<u8>,
}

impl Exit {
    /// Whether it exited with code 0.
    #[must_use]
    pub fn success(&self) -> bool {
        self.code == Some(0)
    }

    /// From the agent's `guest-exec-status` reply.
    fn from_status(status: &Value) -> Result<Option<Exit>, ()> {
        if !status["exited"].as_bool().ok_or(())? {
            return Ok(None);
        }
        let number = |key: &str| status[key].as_i64().and_then(|n| i32::try_from(n).ok());
        let data = |key: &str| match status[key].as_str() {
            Some(encoded) => STANDARD.decode(encoded).map_err(drop),
            None => Ok(Vec::new()),
        };
        Ok(Some(Exit {
            code: number("exitcode"),
            signal: number("signal"),
            stdout: data("out-data")?,
            stderr: data("err-data")?,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_status() {
        assert_eq!(Exit::from_status(&json!({ "exited": false })), Ok(None));
        let exit = Exit::from_status(&json!({
            "exited": true,
            "exitcode": 0,
            "out-data": STANDARD.encode("org.derisk.files\n"),
        }))
        .unwrap()
        .unwrap();
        assert!(exit.success());
        assert_eq!(exit.stdout, b"org.derisk.files\n");
        assert_eq!(exit.stderr.len(), 0);

        let killed = Exit::from_status(&json!({ "exited": true, "signal": 9 }))
            .unwrap()
            .unwrap();
        assert!(!killed.success());
        assert_eq!(killed.signal, Some(9));

        assert!(Exit::from_status(&json!({})).is_err());
        assert!(Exit::from_status(&json!({ "exited": true, "out-data": "%%" })).is_err());
    }
}
