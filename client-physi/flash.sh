#!/bin/bash

PORT="/dev/ttyUSB0"
FQBN="esp32:esp32:esp32"
BAUD="115200"

arduino-cli compile --fqbn $FQBN .

if [ $? -eq 0 ]; then
  arduino-cli upload -p $PORT --fqbn $FQBN . &&
    arduino-cli monitor -p $PORT --config baudrate=$BAUD
fi
