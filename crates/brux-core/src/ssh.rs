use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, bail};
use russh::{ChannelMsg, Disconnect, client, keys};
use tokio::sync::mpsc;

pub struct SshTarget {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
}

pub struct ExecOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<u32>,
}

/// cli -> PTY
#[derive(Debug)]
pub enum ShellCommand {
    Data(Vec<u8>),
    Resize { cols: u16, rows: u16 },
    Close,
}

/// PTY -> cli
#[derive(Debug)]
pub enum ShellEvent {
    Stdout(Vec<u8>),
    Stderr(Vec<u8>),
    ExitStatus(u32),
    Closed,
}

pub struct ShellSession {
    pub cmd_tx: mpsc::Sender<ShellCommand>,
    pub event_rx: mpsc::Receiver<ShellEvent>,
}

struct ClientHandler;

impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &keys::PublicKeyOrCertificate,
    ) -> std::result::Result<bool, Self::Error> {
        Ok(true)
    }
}

async fn connect_and_auth(
    target: &SshTarget,
    inactivity_timeout: Option<Duration>,
) -> Result<client::Handle<ClientHandler>> {
    let config = Arc::new(client::Config {
        inactivity_timeout,
        ..Default::default()
    });

    let mut session =
        client::connect(config, (target.host.as_str(), target.port), ClientHandler).await?;

    let auth = session
        .authenticate_password(target.user.as_str(), target.password.as_str())
        .await?;

    if !auth.success() {
        bail!(
            "SSH Authenticate failed {}@{}:{}",
            target.user,
            target.host,
            target.port
        );
    }
    Ok(session)
}

pub async fn exec_once(target: &SshTarget, command: &str) -> Result<ExecOutput> {
    let session = connect_and_auth(target, Some(Duration::from_secs(30))).await?;

    let mut channel = session.channel_open_session().await?;
    channel.exec(true, command).await?;

    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let mut exit_code = None;

    while let Some(msg) = channel.wait().await {
        match msg {
            ChannelMsg::Data { data } => stdout.extend_from_slice(&data),
            ChannelMsg::ExtendedData { data, ext: 1 } => {
                stderr.extend_from_slice(&data);
            }
            ChannelMsg::ExitStatus { exit_status } => exit_code = Some(exit_status),
            ChannelMsg::Close => break,
            _ => {}
        }
    }

    session
        .disconnect(Disconnect::ByApplication, "", "en")
        .await?;

    Ok(ExecOutput {
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
        exit_code,
    })
}

pub async fn open_shell(target: &SshTarget, cols: u16, rows: u16) -> Result<ShellSession> {
    let session = connect_and_auth(target, None).await?;

    let mut channel = session.channel_open_session().await?;
    channel
        .request_pty(
            true,
            "xterm-256color",
            u32::from(cols),
            u32::from(rows),
            0,
            0,
            &[],
        )
        .await?;
    channel.request_shell(true).await?;

    let (cmd_tx, mut cmd_rx) = mpsc::channel::<ShellCommand>(64);
    let (event_tx, event_rx) = mpsc::channel::<ShellEvent>(256);

    tokio::spawn(async move {
        let mut closed_notified = false;

        loop {
            tokio::select! {
                msg = channel.wait() => {
                   match msg {
                        Some(ChannelMsg::Data { data }) => {
                            if event_tx.send(ShellEvent::Stdout(data.to_vec())).await.is_err() {
                                break;
                            }
                        }
                        Some(ChannelMsg::ExtendedData {data, ext: 1}) => {
                            if event_tx.send(ShellEvent::Stderr(data.to_vec())).await.is_err() {
                                break;
                            }
                        }
                        Some(ChannelMsg::ExitStatus { exit_status }) => {
                            let _ = event_tx.send(ShellEvent::ExitStatus(exit_status)).await;
                        }
                        Some(ChannelMsg::Close) | None => {
                            let _ = event_tx.send(ShellEvent::Closed).await;
                            closed_notified = true;
                            break;
                        }
                        _ => {}
                   }
                }
                 cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(ShellCommand::Data(bytes)) => {
                            if channel.data(&bytes[..]).await.is_err() {
                                break;
                            }
                        }
                        Some(ShellCommand::Resize { cols, rows }) => {
                            let _ = channel
                                .window_change(u32::from(cols), u32::from(rows), 0, 0)
                                .await;
                        }
                        Some(ShellCommand::Close) | None => {
                            let _ = channel.eof().await;
                            let _ = channel.close().await;
                            break;
                        }
                    }
                }
            }
        }

        if !closed_notified {
            let _ = event_tx.send(ShellEvent::Closed).await;
        }

        let _ = session
            .disconnect(Disconnect::ByApplication, "", "en")
            .await;
    });

    Ok(ShellSession { cmd_tx, event_rx })
}
