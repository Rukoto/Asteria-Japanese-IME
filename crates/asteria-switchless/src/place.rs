//! カーソルのある所が、文章を書く所か、コードを書く所か。
//!
//! コードの行では打ったキーをそのまま通し、コメントと文字列の中では日本語も打てるようにするために使う。どの記号がコメントに
//! なるかはプログラミング言語で違うので、窓の題名にあるファイル名の拡張子から言語を決め、その言語の決まりで、カーソルの前を
//! 頭から読む。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// 文章(ふつうのアプリ、コメントの中、文字列の中)。
    Text,
    /// コードやコマンド。
    Code,
}

/// アプリの種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum App {
    Editor,
    Terminal,
    Other,
}

const EDITORS: &[&str] = &[
    "code",
    "code - insiders",
    "vscodium",
    "cursor",
    "windsurf",
    "zed",
    "devenv",
    "sublime_text",
    "notepad++",
    "idea64",
    "pycharm64",
    "webstorm64",
    "phpstorm64",
    "rider64",
    "clion64",
    "goland64",
    "rubymine64",
    "rustrover64",
    "datagrip64",
    "studio64",
    "eclipse",
    "gvim",
    "nvim-qt",
    "neovide",
    "emacs",
    "runemacs",
];
const TERMINALS: &[&str] = &[
    "windowsterminal",
    "openconsole",
    "conhost",
    "cmd",
    "powershell",
    "pwsh",
    "wezterm-gui",
    "alacritty",
    "mintty",
    "tabby",
    "hyper",
    "putty",
    "ttermpro",
    "rlogin",
];

fn app(exe: &str) -> App {
    let name = exe
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(exe)
        .to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    if EDITORS.contains(&name) {
        App::Editor
    } else if TERMINALS.contains(&name) {
        App::Terminal
    } else {
        App::Other
    }
}

/// コメントと文字列の書き方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Syntax {
    /// 行の終わりまでのコメントを始める記号。
    line: &'static [&'static str],
    /// 囲むコメント。
    block: &'static [(&'static str, &'static str)],
    /// 1 行の文字列を囲む記号。
    quotes: &'static [char],
    /// 行をまたぐ文字列を囲む記号。
    long: &'static [&'static str],
}

const SLASH: Syntax = Syntax {
    line: &["//"],
    block: &[("/*", "*/")],
    quotes: &['"', '\''],
    long: &["`"],
};
/// Rust・C++ など、「'」が文字列でない所(寿命、桁の区切り)に出る言語。
const SLASH_NO_APOSTROPHE: Syntax = Syntax {
    quotes: &['"'],
    long: &[],
    ..SLASH
};
const HASH: Syntax = Syntax {
    line: &["#"],
    block: &[],
    quotes: &['"', '\''],
    long: &["\"\"\"", "'''"],
};
const DASH: Syntax = Syntax {
    line: &["--"],
    block: &[("/*", "*/"), ("--[[", "]]")],
    quotes: &['"', '\''],
    long: &[],
};
const PHP: Syntax = Syntax {
    line: &["//", "#"],
    long: &[],
    ..SLASH
};
const POWERSHELL: Syntax = Syntax {
    line: &["#"],
    block: &[("<#", "#>")],
    quotes: &['"', '\''],
    long: &[],
};
const STYLE: Syntax = Syntax {
    line: &[],
    long: &[],
    ..SLASH
};
const BATCH: Syntax = Syntax {
    line: &["::", "rem ", "REM "],
    block: &[],
    quotes: &['"'],
    long: &[],
};
const SEMICOLON: Syntax = Syntax {
    line: &[";"],
    block: &[],
    quotes: &['"'],
    long: &[],
};
/// 端末の 1 行。
const SHELL: Syntax = Syntax {
    line: &["# "],
    block: &[],
    quotes: &['"', '\''],
    long: &[],
};

/// 拡張子の言語。文章のファイルは `Some(None)`、知らない拡張子は `None`。
fn language(extension: &str) -> Option<Option<Syntax>> {
    Some(match extension {
        "md" | "markdown" | "txt" | "rst" | "adoc" | "org" | "tex" | "html" | "htm" | "xml"
        | "csv" | "log" | "srt" => None,
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "vue" | "svelte" | "java" | "kt" | "kts"
        | "go" | "swift" | "dart" | "scala" | "groovy" | "gradle" | "json" | "jsonc" | "json5"
        | "proto" => Some(SLASH),
        "rs" | "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "ino" | "cs" | "fs" | "m"
        | "mm" | "glsl" | "hlsl" | "wgsl" => Some(SLASH_NO_APOSTROPHE),
        "css" | "scss" | "less" => Some(STYLE),
        "php" => Some(PHP),
        "py" | "pyi" | "ipynb" | "rb" | "sh" | "bash" | "zsh" | "fish" | "yml" | "yaml"
        | "toml" | "r" | "jl" | "pl" | "ex" | "exs" | "nix" | "tf" | "cmake" | "mk"
        | "dockerfile" => Some(HASH),
        "sql" | "lua" | "hs" | "elm" | "ada" => Some(DASH),
        "ps1" | "psm1" | "psd1" => Some(POWERSHELL),
        "bat" | "cmd" => Some(BATCH),
        "ini" | "asm" | "el" | "lisp" | "clj" | "scm" | "ahk" => Some(SEMICOLON),
        _ => return None,
    })
}

/// 窓の題名にあるファイル名(「● main.rs - asteria - Visual Studio Code」)の言語。
fn language_of_title(title: &str) -> Option<Option<Syntax>> {
    title
        .split(|c: char| {
            c.is_whitespace() || matches!(c, '/' | '\\' | '(' | ')' | '[' | ']' | '*' | '●' | '—')
        })
        .filter_map(|word| {
            let (name, extension) = word.rsplit_once('.')?;
            (!name.is_empty())
                .then(|| language(&extension.to_ascii_lowercase()))
                .flatten()
        })
        .next()
}

/// `left`(カーソルの前)の終わりが、コメントか文字列の中か。
fn in_words(left: &str, syntax: &Syntax) -> bool {
    let mut rest = left;
    let mut previous = None;
    while let Some(c) = rest.chars().next() {
        if let Some((open, close)) = syntax.block.iter().find(|(open, _)| rest.starts_with(open)) {
            match rest[open.len()..].find(close) {
                Some(end) => rest = &rest[open.len() + end + close.len()..],
                None => return true,
            }
            previous = None;
            continue;
        }
        // 「https://」の「//」や、「a#b」「$#」「--flag」の途中は、コメントの始まりではない。
        let begins = |mark: &str| match mark {
            "//" => previous != Some(':'),
            "#" | "# " | "--" | ";" => previous.map_or(true, char::is_whitespace),
            _ => previous.map_or(true, |p: char| p == '\n'),
        };
        if let Some(mark) =
            (syntax.line.iter()).find(|mark| rest.starts_with(**mark) && begins(mark))
        {
            match rest.find('\n') {
                Some(end) => rest = &rest[end..],
                // 1 行目の「#!」と、記号を打ったばかりのとき(「#include」「--count」かもしれない)は、まだコード。
                None => {
                    let body = &rest[mark.len()..];
                    let command = matches!(*mark, "#" | "--") && !body.starts_with([' ', '#', '-']);
                    return !(command && body.is_ascii());
                }
            }
            previous = None;
            continue;
        }
        if let Some(quote) = syntax.long.iter().find(|quote| rest.starts_with(**quote)) {
            match rest[quote.len()..].find(quote) {
                Some(end) => rest = &rest[2 * quote.len() + end..],
                None => return true,
            }
            previous = None;
            continue;
        }
        // 「don't」の「'」は、文字列の始まりではない。
        let word = previous.is_some_and(char::is_alphanumeric);
        if syntax.quotes.contains(&c) && !(c == '\'' && word) {
            match end_of_string(&rest[1..], c) {
                StringEnd::At(end) => rest = &rest[1 + end..],
                StringEnd::Cut => return true,
            }
            previous = Some(c);
            continue;
        }
        previous = Some(c);
        rest = &rest[c.len_utf8()..];
    }
    false
}

enum StringEnd {
    /// 閉じた後(か、閉じないまま行が終わった所)。
    At(usize),
    /// 閉じる前にカーソルがある。
    Cut,
}

fn end_of_string(text: &str, quote: char) -> StringEnd {
    let mut escaped = false;
    for (at, c) in text.char_indices() {
        match c {
            '\n' => return StringEnd::At(at),
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            _ if c == quote => return StringEnd::At(at + c.len_utf8()),
            _ => {}
        }
    }
    StringEnd::Cut
}

/// 端末で動く AI との対話の画面か。題名に名前か、動いている印(「✳ 直しています」や点字の回る印)が出る。
fn is_ai_chat(title: &str) -> bool {
    const NAMES: &[&str] = &[
        "claude", "codex", "gemini", "copilot", "aider", "opencode", "ollama",
    ];
    let marked = title
        .trim_start()
        .starts_with(|c: char| matches!(c, '✳' | '✦' | '◇' | '\u{2801}'..='\u{28ff}'));
    marked
        || title
            .to_ascii_lowercase()
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| NAMES.contains(&word))
}

/// 今の行だけが見えるアプリでの、囲むコメントの続きの行(「 * 説明」)。
fn continues_block(left: &str, syntax: &Syntax) -> bool {
    let line = left.rsplit('\n').next().unwrap_or(left).trim_start();
    syntax.block.iter().any(|(open, _)| *open == "/*")
        && (line == "*" || line.starts_with("* "))
        && !line.contains("*/")
}

/// カーソルのある所。`exe` はアプリの実行ファイル、`title` は窓の題名、`left` はカーソルの前の文字(分からなければ `None`)。
pub fn place(exe: &str, title: &str, left: Option<&str>) -> Place {
    let words = |syntax: &Syntax| match left {
        Some(left) if in_words(left, syntax) || continues_block(left, syntax) => Place::Text,
        _ => Place::Code,
    };
    match app(exe) {
        App::Other => Place::Text,
        // 題名にファイル名があれば、端末の中のエディター(vim など)。
        App::Terminal if is_ai_chat(title) => Place::Text,
        App::Terminal => match language_of_title(title) {
            Some(Some(syntax)) => words(&syntax),
            Some(None) => Place::Text,
            // 前の行は、コマンドの出力。今の行だけを見る。
            None => {
                let line = left.and_then(|left| left.rsplit('\n').next());
                match line {
                    Some(line) if in_words(line, &SHELL) => Place::Text,
                    _ => Place::Code,
                }
            }
        },
        App::Editor => match language_of_title(title) {
            Some(Some(syntax)) => words(&syntax),
            // 文章のファイルと、ファイルを開いていないとき(設定・AI への質問だけの窓)。
            Some(None) | None => Place::Text,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `|` をカーソルとして、文章を書く所か。
    fn text(title: &str, code: &str) -> bool {
        let (left, _) = code.split_once('|').unwrap_or((code, ""));
        place("Code.exe", title, Some(left)) == Place::Text
    }

    #[test]
    fn code_lines_stay_code() {
        for (title, code) in [
            (
                "main.rs - asteria - Visual Studio Code",
                "fn main() {\n    let x|",
            ),
            (
                "main.rs - a - Visual Studio Code",
                "fn f<'a>(x: &'a str) -> |",
            ),
            (
                "main.rs - a - Visual Studio Code",
                "// 前の行のコメント\nlet |",
            ),
            (
                "app.js - a - Visual Studio Code",
                "const url = 'https://example.com'; |",
            ),
            ("a.cc - a - Visual Studio Code", "#include <st|"),
            ("a.py - a - Visual Studio Code", "print('終わり') |"),
            ("a.py - a - Visual Studio Code", "s = 'it\\'s' + |"),
            ("a.py - a - Visual Studio Code", "#!/usr/bin/env py|"),
            ("q.sql - a - Visual Studio Code", "select a --|"),
            ("a.css - a - Visual Studio Code", ".box { color: #ff|"),
            ("a.yml - a - Visual Studio Code", "name: a#b|"),
            ("a.c - a - Visual Studio Code", "*p = |"),
            ("a.c - a - Visual Studio Code", " * 説明 */ int |"),
        ] {
            assert!(!text(title, code), "{title}: {code}");
        }
    }

    #[test]
    fn comments_and_strings_are_text() {
        for (title, code) in [
            (
                "● main.rs - asteria - Visual Studio Code",
                "let x = 1; // |",
            ),
            ("main.rs - a - Visual Studio Code", "//|"),
            ("main.rs - a - Visual Studio Code", "/* 1 行目\n   2 行目 |"),
            ("main.rs - a - Visual Studio Code", "println!(\"|"),
            ("a.py - a - Visual Studio Code", "x = 1  # |"),
            ("a.py - a - Visual Studio Code", "#日本語|"),
            (
                "a.py - a - Visual Studio Code",
                "def f():\n    \"\"\"説明\n    |",
            ),
            ("app.tsx - a - Cursor", "const s = `1 行目\n|"),
            ("q.sql - a - Visual Studio Code", "select 1 -- |"),
            ("a.ps1 - a - Visual Studio Code", "<# 説明 |"),
            ("a.c - a - Visual Studio Code", " * |"),
            ("a.ts - a - Visual Studio Code", "   * 引数の|"),
            ("README.md - a - Visual Studio Code", "let x|"),
            ("Settings - a - Visual Studio Code", "|"),
        ] {
            assert!(text(title, code), "{title}: {code}");
        }
    }

    #[test]
    fn terminals_look_at_the_current_line() {
        let at = |title: &str, left: Option<&str>| place("WindowsTerminal.exe", title, left);
        assert_eq!(at("PowerShell", None), Place::Code);
        assert_eq!(at("PowerShell", Some("PS C:\\> git com")), Place::Code);
        assert_eq!(
            at("PowerShell", Some("出力の \" が残る\nPS C:\\> git ")),
            Place::Code
        );
        assert_eq!(at("bash", Some("$ git commit -m \"")), Place::Text);
        assert_eq!(at("bash", Some("$ ls # ")), Place::Text);
        assert_eq!(at("✳ Claude Code", Some("")), Place::Text);
        assert_eq!(at("⠂ 直しています", None), Place::Text);
        assert_eq!(at("codex", None), Place::Text);
        assert_eq!(at("C:\\src\\codexample", None), Place::Code);
        assert_eq!(at("main.rs + (~/a) - VIM", Some("// ")), Place::Text);
        assert_eq!(at("main.rs + (~/a) - VIM", Some("let ")), Place::Code);
    }

    #[test]
    fn other_apps_are_text() {
        assert_eq!(
            place("notepad.exe", "main.rs - メモ帳", Some("let ")),
            Place::Text
        );
        assert_eq!(
            place(r"C:\Program Files\x\Slack.exe", "general", None),
            Place::Text
        );
        assert_eq!(
            place(r"C:\x\Cursor.exe", "a.go - x - Cursor", None),
            Place::Code
        );
    }
}
