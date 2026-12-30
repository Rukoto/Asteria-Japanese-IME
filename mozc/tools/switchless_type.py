#!/usr/bin/env python3
"""切り替えなし入力(docs/adr/0115)を、変換サーバーの部品に 1 キーずつ打って試す。

アプリの代わりに文章を持ち、確定した文字とそのまま通ったキーを書き足しながら、カーソルの前の文字を毎回付けて送る
(TIP と同じ)。1 行に 1 つの打ち方を書く。「␣」は Space、「⏎」は Enter、「⌫」は BackSpace、「⎋」は Esc。

  python mozc/tools/switchless_type.py <session_handler_main.exe> --dll <asteria_engine.dll> "kyouhagoogledekensaku⏎"
"""
import argparse
import json
import os
import queue
import re
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

NAMED = {"␣": "Space", "⏎": "Enter", "⌫": "BackSpace", "⎋": "ESC", "⇥": "Tab"}
PASSED = {"␣": " ", "⏎": "\n"}


class Server:
    def __init__(self, exe, models, dll, dictionary, config):
        self.profile = tempfile.TemporaryDirectory(prefix="asteria-switchless-", ignore_cleanup_errors=True)
        env = dict(os.environ, KOTORI_MODEL_DIR=models, KOTORI_RUNTIME_DIR=models, ASTERIA_SWITCHLESS_DATA=models,
                   ASTERIA_ENGINE_DICT=dictionary or str(Path(models) / "asteria_system.dict"))
        if dll:
            env["ASTERIA_ENGINE_DLL"] = str(Path(dll).resolve())
        self.p = subprocess.Popen([str(exe), "--dictionary=oss", f"--profile={self.profile.name}/session"],
                                  cwd=f"{exe}.runfiles/_main", env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.DEVNULL)
        self.lines = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()
        for name, value in config:
            self.send(f"SET_CONFIG\t{name}\t{value}")
        self.send("SEND_KEY\tON")

    def _read(self):
        for line in self.p.stdout:
            self.lines.put(line.decode("utf-8", "replace").rstrip())
        self.lines.put(None)

    def send(self, command):
        self.p.stdin.write((command + "\nSHOW_OUTPUT\n").encode("utf-8"))
        self.p.stdin.flush()
        out, tail = [], False
        while True:
            line = self.lines.get(timeout=60)
            if line is None:
                raise RuntimeError("変換サーバーの部品が終わった: " + "\n".join(out[-10:]))
            out.append(line)
            if tail and line.strip() == "}":
                return "\n".join(out)
            tail |= line.startswith("removed_candidate_words_for_debug {")

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)


def block(text, name):
    m = re.search(rf"^{name} \{{\n(.*?)^\}}", text, re.M | re.S)
    return m.group(1) if m else ""


def values(body):
    return "".join(json.loads('"' + v.replace("\\'", "'") + '"') for v in re.findall(r'^\s+value: "((?:[^"\\]|\\.)*)"', body, re.M))


def type_line(server, keys, left="", trace=None, slowest=None):
    """打ち終わった文章と、最後に残った未確定の文字を返す。"""
    document, preedit = left, ""
    for key in keys:
        name = NAMED.get(key, key)
        # アプリが知らせる「カーソルの前の文字」には、未確定の文字も入っている。
        option = 'context.preceding_text="' + (document + preedit)[-60:].replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'
        started = time.perf_counter()
        out = server.send(f"SEND_KEY_WITH_OPTION\t{name}\t{option}")
        if slowest is not None:
            slowest.append((time.perf_counter() - started) * 1000)
        while (m := re.search(r"delay_millisec: (\d+)", out)) and key in "␣":
            time.sleep(int(m.group(1)) / 1000)
            out = server.send("KOTORI_REFRESH")
        committed = re.search(r'^  value: "(?:[^"\\]|\\.)*"', block(out, "result"), re.M)
        document += values(committed.group(0)) if committed else ""
        preedit = values(block(out, "preedit"))
        if "consumed: true" not in out:
            document = document[:-1] if key == "⌫" else document + PASSED.get(key, key if key not in NAMED else "")
        if trace is not None:
            trace.append((key, document[len(left):], preedit))
    return document[len(left):], preedit


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("exe", type=Path)
    ap.add_argument("keys", nargs="+")
    ap.add_argument("--dll")
    ap.add_argument("--dict")
    ap.add_argument("--models", default="C:/Program Files (x86)/Asteria")
    ap.add_argument("--left", default="", help="打つ前から書いてある文")
    ap.add_argument("--config", action="append", default=[], help="名前=値")
    ap.add_argument("--off", action="store_true", help="切り替えなし入力を切って比べる")
    ap.add_argument("--trace", action="store_true", help="1 キーごとの表示を出す")
    args = ap.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    config = [("asteria_switchless", "false" if args.off else "true")] + [c.split("=", 1) for c in args.config]
    server = Server(args.exe.resolve(), args.models, args.dll, args.dict, config)
    server.send("SEND_KEYS\tai")
    time.sleep(3)
    server.send("SEND_KEY\tESC")
    for keys in args.keys:
        trace = [] if args.trace else None
        document, preedit = type_line(server, keys, args.left, trace)
        for key, done, shown in trace or []:
            print(f"  {key} {done!r} [{shown}]")
        print(f"{keys} → {document!r} [{preedit}]")
        server.send("SEND_KEY\tESC")
        server.send("SEND_KEY\tESC")
    server.close()


if __name__ == "__main__":
    main()
