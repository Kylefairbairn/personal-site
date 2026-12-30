title: Rust PTT
description: A private terminal walkie-talkie for voice communication between two computers on the same network.
slug: projects/rust-ptt
kind: project
date: 2026
tags: Rust, Networking, Encryption
---

## The problem

Two people on the same home or office network need a simple way to talk without relying on an external voice service.

## My contribution

I built `rust-ptt` as a terminal application for two computers on the same network. Users type short commands to start and stop talking. Voice data is encrypted so that only someone with the shared secret key can listen.

## The outcome

The project provides private push-to-talk style voice communication from a terminal window over a local network.
