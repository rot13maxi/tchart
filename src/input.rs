use crate::buffer::DataPoint;
use crate::error::{Error, Result};
use crate::parser::{parse_line, ParseConfig};
use chrono::Local;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader as AsyncBufReader};
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};

#[derive(Clone)]
pub enum DataSource {
    Command(String),
    File(PathBuf, bool), // path, follow
    Stdin,
}

pub struct InputHandler {
    source: DataSource,
    parse_config: ParseConfig,
    buffer_size: usize,
    interval_secs: f64,
}

impl InputHandler {
    pub fn new(
        source: DataSource,
        parse_config: ParseConfig,
        buffer_size: usize,
        interval_secs: f64,
    ) -> Self {
        Self {
            source,
            parse_config,
            buffer_size,
            interval_secs,
        }
    }

    pub async fn start(self, tx: mpsc::Sender<DataPoint>) -> Result<()> {
        match self.source.clone() {
            DataSource::Command(cmd) => self.handle_command(cmd, tx).await,
            DataSource::File(path, follow) => self.handle_file(path, follow, tx).await,
            DataSource::Stdin => self.handle_stdin(tx).await,
        }
    }

    async fn handle_command(self, cmd: String, tx: mpsc::Sender<DataPoint>) -> Result<()> {
        let mut ticker = interval(Duration::from_secs_f64(self.interval_secs));

        loop {
            ticker.tick().await;

            let output = if cfg!(target_os = "windows") {
                Command::new("cmd")
                    .args(["/C", &cmd])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .output()
                    .await
            } else {
                Command::new("sh")
                    .args(["-c", &cmd])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .output()
                    .await
            };

            match output {
                Ok(output) => {
                    let stdout = String::from_utf8_lossy(&output.stdout);

                    for line in stdout.lines() {
                        match parse_line(line, &self.parse_config) {
                            Ok((timestamp, values)) if !values.is_empty() => {
                                let ts = timestamp.unwrap_or_else(|| Local::now());
                                let point = DataPoint::new(ts, values);

                                if tx.send(point).await.is_err() {
                                    return Ok(());
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Command error: {}", e);
                    let point = DataPoint::new(Local::now(), vec![None]);
                    let _ = tx.send(point).await;
                }
            }
        }
    }

    async fn handle_file(
        self,
        path: PathBuf,
        follow: bool,
        tx: mpsc::Sender<DataPoint>,
    ) -> Result<()> {
        if !path.exists() {
            return Err(Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("File not found: {:?}", path),
            )));
        }

        let file = File::open(&path).await?;
        let mut reader = AsyncBufReader::new(file);
        let mut line = String::new();

        loop {
            match reader.read_line(&mut line).await {
                Ok(0) if follow => {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                }
                Ok(0) => break,
                Ok(_) => {
                    match parse_line(&line, &self.parse_config) {
                        Ok((timestamp, values)) if !values.is_empty() => {
                            let ts = timestamp.unwrap_or_else(|| Local::now());
                            let point = DataPoint::new(ts, values);

                            if tx.send(point).await.is_err() {
                                return Ok(());
                            }
                        }
                        _ => {}
                    }
                    line.clear();
                }
                Err(e) => return Err(Error::Io(e)),
            }
        }

        Ok(())
    }

    async fn handle_stdin(self, tx: mpsc::Sender<DataPoint>) -> Result<()> {
        let stdin = tokio::io::stdin();
        let mut reader = AsyncBufReader::new(stdin);
        let mut line = String::new();

        loop {
            match reader.read_line(&mut line).await {
                Ok(0) => break,
                Ok(_) => {
                    match parse_line(&line, &self.parse_config) {
                        Ok((timestamp, values)) if !values.is_empty() => {
                            let ts = timestamp.unwrap_or_else(|| Local::now());
                            let point = DataPoint::new(ts, values);

                            if tx.send(point).await.is_err() {
                                return Ok(());
                            }
                        }
                        _ => {}
                    }
                    line.clear();
                }
                Err(e) => return Err(Error::Io(e)),
            }
        }

        Ok(())
    }
}