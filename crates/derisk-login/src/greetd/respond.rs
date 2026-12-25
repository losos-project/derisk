//! How a login moves on when greetd answers.

use super::{Ask, AuthMessageType, Login, Notice, Phase, Request, Response};

impl Login {
    /// Applies greetd's response to the last request, and returns the next
    /// request to send, if any.
    pub fn respond(&mut self, response: Response) -> Option<Request> {
        match (response, &self.phase) {
            (
                Response::AuthMessage {
                    auth_message_type,
                    auth_message,
                },
                Phase::Waiting,
            ) => match auth_message_type {
                AuthMessageType::Visible | AuthMessageType::Secret => {
                    self.answer.clear();
                    self.asked.push(Ask::of(&auth_message));
                    self.phase = Phase::Prompt {
                        secret: auth_message_type == AuthMessageType::Secret,
                        text: auth_message.trim().to_owned(),
                    };
                    None
                }
                // Shown, and acknowledged at once: greetd waits for an
                // answer to every message, even one that asks nothing.
                AuthMessageType::Info | AuthMessageType::Error => {
                    self.notice = Some(Notice {
                        text: auth_message.trim().to_owned(),
                        error: auth_message_type == AuthMessageType::Error,
                    });
                    Some(Request::PostAuthMessageResponse { response: None })
                }
            },
            (Response::Success, Phase::Waiting) if self.unlock => {
                self.phase = Phase::Started;
                None
            }
            (Response::Success, Phase::Waiting) => {
                self.phase = Phase::Starting;
                Some(Request::StartSession {
                    cmd: self.cmd.clone(),
                    env: self.env.clone(),
                })
            }
            (Response::Success, Phase::Starting) => {
                self.phase = Phase::Started;
                None
            }
            (Response::Success, Phase::Cancelling { retry: true }) => {
                self.asked.clear();
                self.phase = Phase::Waiting;
                Some(Request::CreateSession {
                    username: self.username.clone(),
                })
            }
            (Response::Success, Phase::Cancelling { retry: false }) => {
                self.phase = Phase::User;
                None
            }
            // A wrong password ends greetd's session; cancel what is left of
            // it and ask the same user again, so trying again is just typing.
            (
                Response::Error {
                    error_type,
                    description,
                },
                Phase::Waiting | Phase::Starting,
            ) => {
                let wrong_password = error_type == "auth_error" && self.phase == Phase::Waiting;
                self.notice = Some(Notice {
                    text: if wrong_password {
                        self.wrong().to_owned()
                    } else {
                        description
                    },
                    error: true,
                });
                self.answer.clear();
                self.phase = Phase::Cancelling {
                    retry: wrong_password,
                };
                Some(Request::CancelSession)
            }
            (Response::Error { description, .. }, Phase::Cancelling { .. }) => {
                self.notice = Some(Notice {
                    text: description,
                    error: true,
                });
                self.phase = Phase::User;
                None
            }
            // Nothing was asked; greetd is out of step. Starting over is the
            // one way back to a conversation both sides agree on.
            (response, _) => {
                self.notice = Some(Notice {
                    text: format!("unexpected answer from greetd: {response:?}"),
                    error: true,
                });
                self.answer.clear();
                self.phase = Phase::Cancelling { retry: false };
                Some(Request::CancelSession)
            }
        }
    }
}
