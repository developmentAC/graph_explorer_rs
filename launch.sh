#!/bin/bash

# Graph Explorer Launch Script
# Usage: ./launch.sh [csv_file] [port]

CSV_FILE=$1
PORT=${2:-3000}

echo "🚀 Starting Graph Explorer..."

if [ -n "$CSV_FILE" ]; then
    echo "📁 Loading CSV file: $CSV_FILE"
    cargo run --release -- --csv-file "$CSV_FILE" --port "$PORT"
else
    echo "🌐 Starting server on port $PORT (load CSV via web interface)"
    cargo run --release -- --port "$PORT"
fi
