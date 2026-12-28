"""Exercise gallery input routing, reload and terminal restoration in a private PTY."""
import fcntl
import os
import pty
import re
import select
import signal
import struct
import sys
import tempfile
import termios
import time
from pathlib import Path


def exercise(binary, design):
    pid, fd = pty.fork()
    if not pid:
        os.execve(binary, [binary, "run", "--design", str(design)], {"TERM": "xterm-256color"})

    def resize(width, height):
        fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))

    def expect(marker, keys=b""):
        if keys:
            os.write(fd, keys)
        deadline = time.monotonic() + 5
        data = b""
        while time.monotonic() < deadline:
            if select.select([fd], [], [], 0.1)[0]:
                data += os.read(fd, 65536)
                if marker in re.sub(rb"\x1b\[[\d;]*m", b"", data):
                    return
        raise AssertionError(f"Missing marker {marker!r}")

    try:
        resize(100, 30)
        expect(b"Render queue")
        # Unsolicited terminal strings do not own navigation or quit. Split a
        # response across polls to exercise the live decoder's retained state.
        os.write(fd, b"\x1b]52;c;q\r")
        time.sleep(0.15)
        expect(b"Library", b"\x072")
        expect(b"Render queue", b"\x1bPq3\r\x1b\\1")
        expect(b"Library", b"2")
        expect(b"Project name", b"3")
        expect(b"Editing", b"\r")
        expect(b"qPaste", b"\x1b[200~qPaste\x1b[201~")
        expect(b"Gallery controls", b"\r?")
        expect(b"1000000", b"\r4\x1b[F")
        design.unlink()
        os.mkfifo(design)
        expect(b"Reload failed", b"r")
        design.unlink()
        expect(b"Render queue", b"1")
        expect(b"STAGE", b"4")
        design.write_text("border = 'invalid'\n")
        expect(b"Reload failed", b"r")
        design.write_text("extends = 'mono'\n")
        expect(b"Design reloaded", b"r")
        resize(35, 10)
        expect(b"resize to")
        resize(80, 24)
        expect(b"STAGE")
        expect(b"Processes", b"7")
        expect(b"compiler-", b"/compiler")
        expect(b"1000000", b"\r8")
        expect(b"EDIT", b"\r")
        expect(b"qPaste", b"\x1b[200~qPaste\x1b[201~")
        expect(b"Undone", b"\x15")
        expect(b"Redone", b"\x19")
        expect(b"Proposal staged", b"\x10")
        expect(b"synthetic proposal", b"\x10")
        expect(b"Discarded", b"n")
        os.write(fd, b"\x1b")
        time.sleep(0.15)
        expect(b"Commands", b"9")
        expect(b"Scanner", b"\t")
        # A second scanner frame must arrive without keyboard input.
        expect("█".encode())
        expect(b"Paused", b" ")
        expect(b"Space pause", b" ")
        expect("█".encode())
        expect(b"\x1b[?1049l", b"q")
        for _ in range(200):
            who, code = os.waitpid(pid, os.WNOHANG)
            if who:
                pid = None
                assert os.waitstatus_to_exitcode(code) == 0
                assert termios.tcgetattr(fd)[3] & termios.ICANON
                return
            time.sleep(0.01)
        raise AssertionError("Gallery did not exit")
    finally:
        if pid:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
        os.close(fd)


with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / "gallery.toml"
    path.write_text("extends = 'vesper'\n")
    exercise(str(Path(sys.argv[1]).resolve()), path)
    print("PASS   gallery PTY, control-string rejection, paste, modal focus, virtual table, reload, resize, animation and cleanup")
