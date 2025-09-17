use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use std::io::IsTerminal;

mod error;
mod buffer;
mod parser;
mod input;
mod chart;
mod ui;

use error::Result;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(help = "Command to execute repeatedly (quote if contains pipes)")]
    command: Option<String>,

    #[arg(short = 'f', long, help = "Read data from file")]
    file: Option<PathBuf>,

    #[arg(short = 'i', long, default_value = "2", help = "Update interval in seconds")]
    interval: f64,

    #[arg(short = 'b', long, default_value = "450", help = "Buffer size (number of data points)")]
    buffer_size: usize,

    #[arg(short = 'd', long, default_value = " ", help = "Field delimiter for file/pipe input")]
    delimiter: String,

    #[arg(short = 't', long, value_enum, default_value = "line", help = "Chart type")]
    chart_type: ChartType,

    #[arg(short = 'j', long, help = "JSON field path(s) to extract (comma-separated)")]
    json_fields: Option<String>,

    #[arg(short = 'n', long, help = "Series names (comma-separated)")]
    names: Option<String>,

    #[arg(long, help = "Follow file (like tail -f)")]
    follow: bool,

    #[arg(long, help = "Debug mode - print raw data instead of chart")]
    debug: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ChartType {
    Line,
    Bar,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    if args.debug {
        run_debug_mode(args).await
    } else {
        run_chart_mode(args).await
    }
}

async fn run_debug_mode(args: Args) -> Result<()> {
    use crate::input::{DataSource, InputHandler};
    use crate::parser::ParseConfig;
    use tokio::sync::mpsc;

    let input_mode = determine_input_mode(&args);
    eprintln!("Debug mode - Input: {:?}", input_mode);

    let data_source = match &input_mode {
        InputMode::Command(cmd) => DataSource::Command(cmd.clone()),
        InputMode::File(path) => DataSource::File(path.clone(), args.follow),
        InputMode::Pipe => DataSource::Stdin,
    };

    let parse_config = ParseConfig::new(
        args.delimiter.clone(),
        args.json_fields.clone(),
    );

    let input_handler = InputHandler::new(
        data_source,
        parse_config,
        args.buffer_size,
        args.interval,
    );

    let (tx, mut rx) = mpsc::channel(100);

    // Start input handler
    let handle = tokio::spawn(async move {
        let _ = input_handler.start(tx).await;
    });

    // Print received data points
    while let Some(point) = rx.recv().await {
        print!("{}", point.timestamp.format("%H:%M:%S"));
        for value in &point.values {
            if let Some(v) = value {
                print!(" {:.2}", v);
            } else {
                print!(" N/A");
            }
        }
        println!();
    }

    handle.abort();
    Ok(())
}

async fn run_chart_mode(args: Args) -> Result<()> {
    let input_mode = determine_input_mode(&args);

    // If stdout is not a terminal (e.g., piped), we can't run UI mode
    if !std::io::stdout().is_terminal() {
        eprintln!("Error: Cannot run chart mode when stdout is redirected.");
        eprintln!("Use --debug flag for non-interactive output.");
        std::process::exit(1);
    }

    // If stdin is piped, warn the user about limited interactivity
    if matches!(input_mode, InputMode::Pipe) {
        eprintln!("Note: Running in pipe mode. Keyboard controls are disabled.");
        eprintln!("Chart will continue displaying after input ends.");
        eprintln!("Use Ctrl+C to exit.");
    }

    let mut app = ui::App::new(args, input_mode)?;
    app.run().await
}

#[derive(Debug, Clone)]
enum InputMode {
    Command(String),
    File(PathBuf),
    Pipe,
}

fn determine_input_mode(args: &Args) -> InputMode {
    if let Some(cmd) = &args.command {
        InputMode::Command(cmd.clone())
    } else if let Some(file) = &args.file {
        InputMode::File(file.clone())
    } else if !std::io::stdin().is_terminal() {
        // Only use pipe mode if stdin is actually piped
        InputMode::Pipe
    } else {
        // No input source specified and no pipe
        eprintln!("Error: No input source specified. Use -h for help.");
        eprintln!("Usage:");
        eprintln!("  tchart 'command'              # Execute command repeatedly");
        eprintln!("  tchart -f file.txt            # Read from file");
        eprintln!("  echo data | tchart            # Pipe data");
        std::process::exit(1);
    }
}
