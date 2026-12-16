---
title: Install
titleTemplate: Guides
description: How to install and run Rudis on Linux, macOS and Windows
lastUpdated: false
editLink: false
prev: false
next: false
---

# Install

This guide covers installing and running the Rudis server on Linux, macOS
and Windows.

## Binary install

Download the Rudis package matching your platform from the
[release page](https://github.com/sleeprite/rudis/tree/master/release),
then start the server with the regular commands for your system.

### Windows

```sh
// plain start
start rudis-server.exe

// start with a config file
start rudis-server.exe --config ./config/rudis.conf

// start with command line options
start rudis-server.exe --port 6379
```

### macOS

```sh
// plain start
./rudis-server

// start with a config file
./rudis-server --config ./config/rudis.conf

// start with command line options
./rudis-server --port 6379
```

### Linux

```sh
// plain start
./rudis-server

// start with a config file
./rudis-server --config ./config/rudis.conf

// start with command line options
./rudis-server --port 6379
```

## Docker install

Start Rudis in a Docker container:

```sh
// plain start
docker run -p 6379:6379 ghcr.io/sleeprite/rudis:latest

// start with command line options
docker run -p 6379:8848 ghcr.io/sleeprite/rudis:latest --port 8848
```

## Build from source

If you prefer building a package from source, use the usual cargo commands:

```sh
// plain start
cargo run

// start with options
cargo run -- --port 8848
cargo run -- --save 20/1 60/2

// start with a config file
cargo run -- --config rudis.conf

// build
cargo build

cargo build --release --target=x86_64-unknown-linux-musl

cargo build --release

// lint
cargo clippy
```
