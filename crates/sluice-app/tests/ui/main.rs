//! UI tests of the app, built as one program to keep `target` small.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;

mod advanced;
mod after_upload;
mod agent;
mod archives;
mod browse;
mod commands;
mod compare;
mod connect;
mod customise;
mod diff;
mod duplicate;
mod edit;
mod editor;
mod editor_comfort;
mod editor_safety;
mod editor_tabs;
mod folders;
mod groups;
mod helpers;
mod import;
mod jump;
mod keyboard;
mod keyboard_keys;
mod language;
mod layout;
mod live;
mod local_edit;
mod login;
mod logs;
mod manage;
mod marking;
mod naming;
mod operation;
mod pace;
mod permissions;
mod preview;
mod protocols;
mod queue;
mod quit;
mod scrolling;
mod search;
mod server_search;
mod servers;
mod sudo;
mod tab_strip;
mod tabs;
mod terminal;
mod terminal_window;
mod transfer;
mod upload_on_save;
mod versions;
