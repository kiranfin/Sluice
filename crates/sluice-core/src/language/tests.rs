use super::*;

fn of(name: &str) -> &'static str {
    Language::of(name, "").name
}

#[test]
fn every_covered_type_is_found_by_the_name_of_a_file() {
    let files = [
        ("index.html", "HTML"),
        ("style.css", "CSS"),
        ("theme.scss", "SCSS"),
        ("app.mjs", "JavaScript"),
        ("app.ts", "TypeScript"),
        ("view.jsx", "JSX"),
        ("view.tsx", "TSX"),
        ("config.php", "PHP"),
        ("App.vue", "Vue"),
        ("App.svelte", "Svelte"),
        ("base.html.twig", "Twig"),
        ("package.json", "JSON"),
        ("docker-compose.yml", "YAML"),
        ("Cargo.toml", "TOML"),
        ("php.ini", "INI"),
        ("nginx.service", "INI"),
        ("default.conf", "INI"),
        (".env", ".env"),
        (".env.local", ".env"),
        ("production.env", ".env"),
        ("sitemap.xml", "XML"),
        ("logo.svg", "SVG"),
        ("nginx.conf", "nginx"),
        (".htaccess", "Apache"),
        ("apache2.conf", "Apache"),
        ("Dockerfile", "Dockerfile"),
        ("Dockerfile.dev", "Dockerfile"),
        ("Makefile", "Makefile"),
        ("crontab", "Crontab"),
        ("ssh_config", "SSH Config"),
        ("sshd_config", "SSHD Config"),
        ("deploy.sh", "Bash"),
        (".bashrc", "Bash"),
        ("start.bat", "Batch"),
        ("main.py", "Python"),
        ("Gemfile", "Ruby"),
        ("main.go", "Go"),
        ("main.rs", "Rust"),
        ("Main.java", "Java"),
        ("Main.kt", "Kotlin"),
        ("main.c", "C"),
        ("main.cpp", "C++"),
        ("Program.cs", "C#"),
        ("init.lua", "Lua"),
        ("schema.sql", "SQL"),
        ("README.md", "Markdown"),
        ("users.csv", "CSV"),
        ("error.log", "Log"),
        ("fix.patch", "Diff"),
    ];
    for (file, language) in files {
        assert_eq!(of(file), language, "{file}");
    }
    let listed: Vec<&str> = files.iter().map(|(_, language)| *language).collect();
    for language in Language::colored() {
        assert!(listed.contains(&language.name), "{}", language.name);
    }
}

#[test]
fn names_are_read_without_regard_to_case() {
    assert_eq!(of("INDEX.HTML"), "HTML");
    assert_eq!(of("dockerfile"), "Dockerfile");
    assert_eq!(of("GNUmakefile"), "Makefile");
}

#[test]
fn what_is_not_known_is_plain_text() {
    for file in ["robots.txt", "deploy.ps1", "LICENSE", "access.log.1", ""] {
        assert_eq!(Language::of(file, ""), Language::PLAIN, "{file}");
    }
}

#[test]
fn the_first_line_tells_where_the_name_does_not() {
    let lines = [
        ("#!/bin/bash", "Bash"),
        ("#!/bin/sh -e", "Bash"),
        ("#! /usr/bin/env python3", "Python"),
        ("#!/usr/bin/env -S node --no-warnings", "JavaScript"),
        ("#!/usr/bin/php8.3", "PHP"),
        ("#!/usr/local/bin/ruby", "Ruby"),
        ("<?php declare(strict_types=1);", "PHP"),
        ("<?xml version=\"1.0\"?>", "XML"),
        ("#!/usr/bin/perl", "Text"),
        ("#!", "Text"),
        ("#!/usr/bin/env", "Text"),
        ("hello", "Text"),
    ];
    for (line, language) in lines {
        assert_eq!(Language::of("run", line).name, language, "{line}");
    }
}

#[test]
fn the_name_and_the_ending_come_before_the_first_line() {
    assert_eq!(Language::of("notes.md", "#!/bin/bash").name, "Markdown");
    assert_eq!(Language::of(".env.local", "#!/bin/bash").name, ".env");
}
