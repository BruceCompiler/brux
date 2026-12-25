use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;


use brux_core::ssh::{ShellCommand, ShellEvent, SshTarget, open_shell};
use crossterm::event::{self, Event};
use crossterm::{event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers}, terminal::{disable_raw_mode, enable_raw_mode, size}};
use anyhow::{Result, bail};

struct RawModeGuard;

impl RawModeGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn key_to_bytes_basic(key: KeyEvent) -> Option<Vec<u8>> {
    if key.kind == KeyEventKind::Release {
        return None;
    }

    match key.code {
        KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let lower = c.to_ascii_lowercase();
            if lower.is_ascii_lowercase() {
                Some(vec![lower as u8 - b'a' + 1])
            } else {
                None 
            }
        }
        KeyCode::Char(c) => Some(c.to_string().into_bytes()),
        KeyCode::Enter => Some(b"\r".to_vec()),
        KeyCode::Backspace => Some(b"\x7f".to_vec()),
        KeyCode::Tab => Some(b"\t".to_vec()),
        _ => None,         
    }
}

#[tokio::main]
async fn main() -> Result<()> {

    let args: Vec<String> = std::env::args().collect();

    if args.len() != 5 {
        bail!("Usage: {} <host> <port> <user> <password>", args[0]);
    }

    let target = SshTarget{
        host: args[1].clone(),
        port: args[2].parse()?,
        user: args[3].clone(),
        password: args[4].clone()
    };

    let (cols, rows) = size().unwrap_or((80, 24));
    let mut session = open_shell(&target, cols, rows).await?;

    let _raw = RawModeGuard::enter()?;

    let stop = Arc::new(AtomicBool::new(false));
    let stop_reader = Arc::clone(&stop);
    let cmd_tx = session.cmd_tx;

    let input_thread = std::thread::spawn(move || {
        while !stop_reader.load(Ordering::Relaxed) {
            match event::poll(Duration::from_millis(50)) {
                Ok(true) => match event::read() {
                    Ok(Event::Key(key)) => {
                        if let Some(bytes) = key_to_bytes_basic(key)
                            && cmd_tx.blocking_send(ShellCommand::Data(bytes)).is_err()
                        {
                            break;
                        }
                    }
                    Ok(_) => {},
                    Err(_) => break,
                },
                Ok(false) => {},
                Err(_) => break,
            }
        }
    });

    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    let mut exit_code = None;

    while let Some(ev) = session.event_rx.recv().await {
        match ev {
            ShellEvent::Stdout(bytes) => {
                stdout.write_all(&bytes)?;
                stdout.flush()?;
            }
            ShellEvent::Stderr(bytes) => {
                stderr.write_all(&bytes)?;
                stderr.flush()?;
            }
            ShellEvent::ExitStatus(code) => exit_code = Some(code),
            ShellEvent::Closed => break
        }
    }

    stop.store(true, Ordering::Relaxed);
    let _ = input_thread.join();

    drop(_raw);
    println!("\n[Session closed, exit_code = {:?}]", exit_code);

    Ok(())
}
