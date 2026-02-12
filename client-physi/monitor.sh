#!/bin/bash

PORT="/dev/ttyUSB0"
BAUD="115200"

arduino-cli monitor -p $PORT --config baudrate=$BAUD
