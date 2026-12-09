#!/bin/bash
# Firmware size checker for BDLMinerV2 OTA partitions
# Usage: ./check_firmware_size.sh <partition_csv> <firmware_bin>
# Exit codes: 0 = OK, 1 = warning (>=90%), 2 = error (>=95% or >100%)

set -euo pipefail

PARTITION_CSV="${1:-}"
FIRMWARE_BIN="${2:-}"

if [[ -z "$PARTITION_CSV" || -z "$FIRMWARE_BIN" ]]; then
    echo "Usage: $0 <partition_csv> <firmware_bin>"
    exit 1
fi

if [[ ! -f "$PARTITION_CSV" ]]; then
    echo "ERROR: Partition CSV not found: $PARTITION_CSV"
    exit 1
fi

if [[ ! -f "$FIRMWARE_BIN" ]]; then
    echo "ERROR: Firmware binary not found: $FIRMWARE_BIN"
    exit 1
fi

# Extract app0 partition size from CSV (hex format like 0x1E0000)
SLOT_HEX=$(grep '^app0' "$PARTITION_CSV" | cut -d',' -f5 | tr -d ' ' | tr -d '\r')
if [[ -z "$SLOT_HEX" ]]; then
    echo "ERROR: Could not find app0 partition in $PARTITION_CSV"
    exit 1
fi

# Convert hex to decimal
SLOT_SIZE=$((SLOT_HEX))
FIRMWARE_SIZE=$(stat -c%s "$FIRMWARE_BIN")
USAGE_PCT=$(( FIRMWARE_SIZE * 100 / SLOT_SIZE ))
MARGIN_BYTES=$(( SLOT_SIZE - FIRMWARE_SIZE ))
MARGIN_PCT=$(( 100 - USAGE_PCT ))

# Output results
BOARD_NAME=$(basename "$FIRMWARE_BIN" .bin)
echo "=== Firmware Size Check ==="
echo "Board:        $BOARD_NAME"
echo "Partition:    $PARTITION_CSV"
echo "Firmware:     $FIRMWARE_BIN"
echo "Slot size:    $SLOT_SIZE bytes (0x$(printf "%X" "$SLOT_SIZE"))"
echo "Firmware:     $FIRMWARE_SIZE bytes (0x$(printf "%X" "$FIRMWARE_SIZE"))"
echo "Usage:        ${USAGE_PCT}%"
echo "Margin:       $MARGIN_BYTES bytes ($MARGIN_PCT%)"
echo ""

# Check thresholds
if [[ $USAGE_PCT -ge 100 ]]; then
    echo "ERROR: Firmware EXCEEDS partition slot (${USAGE_PCT}% >= 100%)"
    exit 2
elif [[ $USAGE_PCT -ge 95 ]]; then
    echo "ERROR: Firmware exceeds 95% threshold (${USAGE_PCT}% >= 95%)"
    exit 2
elif [[ $USAGE_PCT -ge 90 ]]; then
    echo "WARNING: Firmware exceeds 90% threshold (${USAGE_PCT}% >= 90%)"
    exit 1
else
    echo "OK: Firmware size within limits (${USAGE_PCT}% < 90%)"
    exit 0
fi