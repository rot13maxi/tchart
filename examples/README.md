# Example Data Files for tchart

This directory contains various example data files to demonstrate tchart's capabilities.

## Files

### simple_values.txt
Single column of numeric values. Perfect for basic time-series visualization.
```bash
./target/release/tchart -f examples/simple_values.txt
```

### cpu_memory.txt
Two columns of space-delimited data (CPU % and Memory MB).
```bash
./target/release/tchart -f examples/cpu_memory.txt -n "CPU %,Memory MB"
```

### json_metrics.txt
JSON formatted data with multiple metrics.
```bash
# Plot all three metrics
./target/release/tchart -f examples/json_metrics.txt -j "cpu,memory,disk" -n "CPU,Memory,Disk"

# Plot just CPU and memory
./target/release/tchart -f examples/json_metrics.txt -j "cpu,memory" -n "CPU %,Memory %"
```

### timestamped_data.txt
Unix timestamp followed by three data values.
```bash
# The first column will be treated as data (not timestamp yet)
./target/release/tchart -f examples/timestamped_data.txt -n "Timestamp,Value1,Value2,Value3"
```

### csv_data.csv
Comma-separated values with header row.
```bash
# Skip the header line and use comma delimiter
tail -n +2 examples/csv_data.csv | ./target/release/tchart -d "," -n "Temp °C,Humidity %,Pressure hPa"
```

### sine_wave.txt
Mathematical sine wave data for smooth visualization.
```bash
./target/release/tchart -f examples/sine_wave.txt -n "Sine Wave"
```

## Interactive Examples

### Follow mode (like tail -f)
```bash
./target/release/tchart -f examples/simple_values.txt --follow
```

### Different chart types
```bash
# Line chart (default)
./target/release/tchart -f examples/simple_values.txt

# Bar chart
./target/release/tchart -f examples/simple_values.txt -t bar
```

### Adjust buffer size and interval
```bash
# Larger buffer for more history
./target/release/tchart -f examples/sine_wave.txt -b 100

# When using with commands, adjust interval
./target/release/tchart -i 1 'echo $RANDOM'
```

## Piping Examples

You can pipe any data file or command output into tchart:

### Pipe existing files
```bash
# Simple values
cat examples/simple_values.txt | ./target/release/tchart

# JSON data with field extraction
cat examples/json_metrics.txt | ./target/release/tchart -j "cpu,memory" -n "CPU,Memory"

# Multiple columns
cat examples/cpu_memory.txt | ./target/release/tchart -n "CPU %,Memory MB"
```

### Generate and pipe random data
```bash
for i in {1..100}; do echo $RANDOM; sleep 0.5; done | ./target/release/tchart
```

### Transform data on the fly
```bash
# Skip CSV header and extract specific columns
tail -n +2 examples/csv_data.csv | awk -F',' '{print $1, $2}' | ./target/release/tchart -n "Temperature,Humidity"

# Extract second column only
cat examples/cpu_memory.txt | awk '{print $2}' | ./target/release/tchart -n "Memory"

# Process JSON with jq
cat examples/json_metrics.txt | jq '.cpu' | ./target/release/tchart -n "CPU Usage"
```

### Continuous monitoring
```bash
# Monitor log file
tail -f /var/log/system.log | grep -o '[0-9]*\.[0-9]*' | ./target/release/tchart

# Watch network stats
while true; do netstat -i | grep en0 | awk '{print $7}'; sleep 1; done | ./target/release/tchart
```