# aHelper

A lightweight CLI utility written in Rust to control power limits, thermal profiles, and hardware settings on **ASUS TUF Gaming A15 (FA506NCG)**

## Requirements

- Linux with the `asus-nb-wmi` kernel module loaded
- `root` privileges (`sudo`) for modifying settings

## Usage

### Get current values
Reading parameters does not require `sudo`:

```bash
aHelper get fppt
aHelper get sppt
aHelper get spl
aHelper get nvboost
aHelper get dgpu
aHelper get panelod
aHelper get thrpolicy
```

### Set values
Modifying parameters requires `sudo`:

```bash
sudo aHelper set fppt 45
sudo aHelper set sppt 35
sudo aHelper set spl 30
sudo aHelper set dgpu 0
```

### Switch profiles

```bash
sudo aHelper profile best-perfomance
sudo aHelper profile balanced
sudo aHelper profile power-save
```

## Disclaimer

This tool writes directly to `/sys/devices/platform/asus-nb-wmi/`. Use at your own risk and ensure the values you set are safe for your specific hardware model.
