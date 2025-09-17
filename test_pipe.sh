#!/bin/bash

# Test piping functionality
echo "Testing pipe input..."

# Create a background process to pipe data
cat examples/simple_values.txt | ./target/release/tchart &
PID=$!

# Let it run for 2 seconds
sleep 2

# Kill the process
kill $PID 2>/dev/null

if [ $? -eq 0 ]; then
    echo "Process was running and killed successfully"
else
    echo "Process already exited"
fi

echo ""
echo "Testing with debug mode (should work without issues):"
cat examples/simple_values.txt | ./target/release/tchart --debug | head -5