use crate::buffer::{DataPoint, TimeSeriesBuffer};
use crate::chart::ChartRenderer;
use crate::error::Result;
use crate::input::{DataSource, InputHandler};
use crate::parser::ParseConfig;
use crate::{Args, InputMode};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io::{self, IsTerminal};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task;
use tokio::signal;

pub struct App {
    args: Args,
    input_mode: InputMode,
    buffer: Arc<Mutex<TimeSeriesBuffer>>,
    chart_renderer: ChartRenderer,
    error_message: Arc<Mutex<Option<String>>>,
    paused: Arc<Mutex<bool>>,
    should_quit: Arc<Mutex<bool>>,
}

impl App {
    pub fn new(args: Args, input_mode: InputMode) -> Result<Self> {
        let buffer = Arc::new(Mutex::new(TimeSeriesBuffer::new(args.buffer_size)));

        if let Some(names) = &args.names {
            let names: Vec<String> = names.split(',').map(|s| s.trim().to_string()).collect();
            buffer.lock().unwrap().set_series_names(names);
        }

        let chart_renderer = ChartRenderer::new(args.chart_type);

        Ok(Self {
            args,
            input_mode,
            buffer,
            chart_renderer,
            error_message: Arc::new(Mutex::new(None)),
            paused: Arc::new(Mutex::new(false)),
            should_quit: Arc::new(Mutex::new(false)),
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        // Setup terminal
        let mut terminal = setup_terminal()?;

        // Ensure cleanup happens even on error
        let result = self.run_app(&mut terminal).await;

        // Always cleanup terminal
        let _ = cleanup_terminal(&mut terminal);

        result
    }

    async fn run_app(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
        let (tx, mut rx) = mpsc::channel::<DataPoint>(100);

        // Check if we're in pipe mode - this affects keyboard handling
        let is_pipe_mode = matches!(self.input_mode, InputMode::Pipe);

        // Set up signal handlers (especially important for pipe mode where keyboard is disabled)
        let should_quit_signal = Arc::clone(&self.should_quit);
        tokio::spawn(async move {
            let _ = signal::ctrl_c().await;
            *should_quit_signal.lock().unwrap() = true;
        });

        let data_source = match &self.input_mode {
            InputMode::Command(cmd) => DataSource::Command(cmd.clone()),
            InputMode::File(path) => DataSource::File(path.clone(), self.args.follow),
            InputMode::Pipe => {
                // Verify stdin is actually available for reading
                if std::io::stdin().is_terminal() {
                    return Err("No data available on stdin. Use -h for help.".into());
                }
                DataSource::Stdin
            }
        };

        let parse_config = ParseConfig::new(
            self.args.delimiter.clone(),
            self.args.json_fields.clone(),
        );

        let input_handler = InputHandler::new(
            data_source,
            parse_config,
            self.args.buffer_size,
            self.args.interval,
        );


        let data_task = task::spawn(async move {
            let _ = input_handler.start(tx).await;
        });

        let buffer_update = Arc::clone(&self.buffer);
        let paused_update = Arc::clone(&self.paused);

        task::spawn(async move {
            while let Some(point) = rx.recv().await {
                if !*paused_update.lock().unwrap() {
                    buffer_update.lock().unwrap().push(point);
                }
            }
            // Channel closed - input stream ended, but keep displaying
        });

        let buffer_render = Arc::clone(&self.buffer);
        let error_msg_render = Arc::clone(&self.error_message);
        let should_quit = Arc::clone(&self.should_quit);

        loop {
            // Check if we should quit at the start of each iteration
            if *should_quit.lock().unwrap() {
                break;
            }

            let buffer_lock = buffer_render.lock().unwrap();
            let error_lock = error_msg_render.lock().unwrap();

            terminal.draw(|f| {
                let area = f.area();
                self.chart_renderer.render(
                    f,
                    area,
                    &*buffer_lock,
                    error_lock.as_deref(),
                );
            })?;

            drop(buffer_lock);
            drop(error_lock);

            // Only handle keyboard events if not in pipe mode
            // In pipe mode, stdin is used for data, not keyboard input
            if !is_pipe_mode {
                if event::poll(Duration::from_millis(100))? {
                    if let Event::Key(key) = event::read()? {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Char('Q') => {
                                *should_quit.lock().unwrap() = true;
                                break;
                            }
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                *should_quit.lock().unwrap() = true;
                                break;
                            }
                            KeyCode::Char(' ') | KeyCode::Char('p') | KeyCode::Char('P') => {
                                let mut paused = self.paused.lock().unwrap();
                                *paused = !*paused;

                                let mut error = self.error_message.lock().unwrap();
                                *error = if *paused {
                                    Some("PAUSED - Press SPACE to resume".to_string())
                                } else {
                                    None
                                };
                            }
                            KeyCode::Char('r') | KeyCode::Char('R') => {
                                self.buffer.lock().unwrap().clear();
                                *self.error_message.lock().unwrap() = Some("Buffer cleared".to_string());
                            }
                            _ => {}
                        }
                    }
                }
            } else {
                // In pipe mode, just a short delay to avoid busy-waiting
                // Shorter delay makes Ctrl+C more responsive
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }

        data_task.abort();

        Ok(())
    }
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn cleanup_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}