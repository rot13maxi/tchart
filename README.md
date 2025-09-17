# tchart - Terminal Time-Series Charting Tool

A command-line utility for visualizing time-series data in the terminal. Perfect for monitoring system metrics, API responses, or any data stream over time.

## Features

- **Multiple input modes**: Execute commands, read from files, or pipe data
- **Real-time visualization**: Live-updating charts in your terminal
- **Flexible data parsing**: Supports numeric values, JSON, and delimited formats
- **Interactive controls**: Pause, resume, and clear data on the fly
- **Statistics display**: Shows min, max, average, and latest values
- **Multiple series**: Plot multiple data series on the same chart

## Installation

```bash
cargo build --release
sudo cp target/release/tchart /usr/local/bin/
```

## Usage

### Mode 1: Command Execution

Execute a command repeatedly and chart its output:

```bash
# Monitor disk usage
tchart "df -h | grep /dev/sda1 | awk '{print \$5}' | tr -d '%'"

# Track system load
tchart "uptime | awk '{print \$(NF-2)}' | tr -d ','"

# Monitor API response time
tchart "curl -o /dev/null -s -w '%{time_total}' https://api.example.com"

# Custom interval (5 seconds)
tchart -i 5 "your-command-here"
```

### Mode 2: Pipe Input

Pipe data files or command output into tchart:

```bash
# For interactive terminal UI (requires terminal output)
cat examples/simple_values.txt | tchart
tail -f app.log | grep METRIC | tchart

# For non-interactive text output (when redirecting or scripting)
cat data.txt | tchart --debug
cat metrics.json | tchart --debug -j "value"

# Process CSV files
tail -n +2 data.csv | tchart -d ","

# Continuous stream
while true; do echo $RANDOM; sleep 1; done | tchart
```

**Important Notes about Pipe Mode**:
- When stdin is piped, keyboard controls (q, space, r) are disabled
- The chart continues displaying after input ends (use Ctrl+C to exit)
- Use `--debug` flag when redirecting output or running in scripts
- Perfect for viewing a snapshot of data that then stays on screen

### Mode 3: File Input

Read data from a file:

```bash
# Static file
tchart -f data.txt

# Follow file (like tail -f)
tchart -f metrics.log --follow
```

## Data Formats

### Single Numeric Value
```
42.5
38.2
41.7
```

### JSON Format
```json
{"value": 42.5}
{"cpu": 45.2, "memory": 78.3}
```

With field extraction:
```bash
tchart -j "cpu,memory" "your-json-producing-command"
```

### Delimited Data
Space-delimited (default):
```
1234567890 42.5 38.2
1234567891 41.7 39.1
```

Custom delimiter:
```bash
tchart -d "," -f data.csv
```

## Keyboard Controls

- `q` or `Ctrl+C`: Quit
- `Space` or `p`: Pause/Resume
- `r`: Clear buffer and restart

## Command-Line Options

```
Options:
  -f, --file <FILE>           Read data from file
  -i, --interval <SECONDS>    Update interval (default: 2)
  -b, --buffer-size <SIZE>    Buffer size in data points (default: 450)
  -d, --delimiter <DELIM>     Field delimiter (default: space)
  -t, --type <TYPE>           Chart type: line or bar (default: line)
  -j, --json-fields <FIELDS>  JSON field paths to extract (comma-separated)
  -n, --names <NAMES>         Series names (comma-separated)
  --follow                    Follow file like tail -f
  --debug                     Debug mode - print raw data
  -h, --help                  Print help
  -V, --version               Print version
```

## Examples

### Monitor Multiple Metrics

```bash
# CPU and Memory from JSON
tchart -j "cpu,memory" -n "CPU,Memory" "your-monitoring-script"

# Multiple values from command output
tchart "echo $(uptime | awk '{print \$(NF-2)}' | tr -d ',') $(free -m | awk 'NR==2{printf \"%.2f\", \$3*100/\$2}')"
```

### Custom Visualization

```bash
# Bar chart with 1-second updates
tchart -t bar -i 1 "your-command"

# Large buffer for long-term monitoring
tchart -b 1000 -i 60 "your-hourly-check"
```

## Building from Source

```bash
git clone https://github.com/yourusername/tchart.git
cd tchart
cargo build --release
```

## License

MIT