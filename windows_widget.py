import ctypes as c
from ctypes import wintypes as w
import base64
import math
import queue
import struct
import subprocess
import threading
import tkinter as tk
from tkinter import ttk
import zlib

from core import ENGINE

user = c.WinDLL("user32", use_last_error=True)


def api(name, result, *args):
    fn = getattr(user, name)
    fn.restype, fn.argtypes = result, list(args)
    return fn


foreground = api("GetForegroundWindow", w.HWND)
ancestor = api("GetAncestor", w.HWND, w.HWND, w.UINT)
style = api("GetWindowLongW", w.LONG, w.HWND, c.c_int)
set_style = api("SetWindowLongW", w.LONG, w.HWND, c.c_int, w.LONG)
set_position = api("SetWindowPos", w.BOOL, w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT)
thread_id = api("GetWindowThreadProcessId", w.DWORD, w.HWND, c.POINTER(w.DWORD))
keyboard_layout = api("GetKeyboardLayout", c.c_void_p, w.DWORD)


class GuiInfo(c.Structure):
    _fields_ = [("size", w.DWORD), ("flags", w.DWORD)] + [
        (key, w.HWND) for key in ("active", "focus", "capture", "menu", "move", "caret")
    ] + [("rect", w.RECT)]


gui_info = api("GetGUIThreadInfo", w.BOOL, w.DWORD, c.POINTER(GuiInfo))
work_area = api("SystemParametersInfoW", w.BOOL, w.UINT, w.UINT, c.c_void_p, w.UINT)


def dock_position(rect, width, height):
    return (max(rect.left, rect.right - width - 12),
            max(rect.top, rect.top + (rect.bottom - rect.top - height) // 2))


def dot_image(color):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    pixels = bytearray()
    for y in range(44):
        pixels.append(0)
        for x in range(44):
            sums = [0, 0, 0]
            count = 0
            for sy in range(4):
                for sx in range(4):
                    dx, dy = x + (sx + 0.5) / 4 - 22, y + (sy + 0.5) / 4 - 22
                    radius = math.hypot(dx, dy)
                    if radius > 19:
                        continue
                    if radius > 17.5:
                        rgb = (190, 228, 226)
                    elif radius < 3.2:
                        rgb = (248, 255, 254)
                    else:
                        light = 1.12 - (dy + 19) / 190
                        rgb = tuple(min(255, int(c * light)) for c in color)
                    for i in range(3):
                        sums[i] += rgb[i]
                    count += 1
            pixels.extend([*(n // count for n in sums), count * 255 // 16] if count else (0, 0, 0, 0))
    header = struct.pack(">IIBBBBB", 44, 44, 8, 6, 0, 0, 0)
    return base64.b64encode(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) +
                            chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b""))


def target():
    hwnd = foreground()
    info = GuiInfo()
    info.size = c.sizeof(info)
    if hwnd and gui_info(thread_id(hwnd, None), c.byref(info)) and info.focus:
        return hwnd, info.focus
    return None


def keyboard_language(destination):
    hwnd = destination[1] if destination else foreground()
    tid = thread_id(hwnd, None) if hwnd else 0
    layout = keyboard_layout(tid) if tid else None
    primary = (layout or 0) & 0x3ff
    if primary == 0x29:
        return "fa", False
    return "en", primary != 0x09


class Keyboard(c.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD),
                ("time", w.DWORD), ("extra", c.c_size_t)]


class Mouse(c.Structure):
    _fields_ = [("x", w.LONG), ("y", w.LONG), ("data", w.DWORD), ("flags", w.DWORD),
                ("time", w.DWORD), ("extra", c.c_size_t)]


class Payload(c.Union):
    _fields_ = [("keyboard", Keyboard), ("mouse", Mouse)]


class Input(c.Structure):
    _fields_ = [("kind", w.DWORD), ("payload", Payload)]


send_input = api("SendInput", w.UINT, w.UINT, c.POINTER(Input), c.c_int)


def insert(text):
    units = memoryview(text.encode("utf-16-le")).cast("H")
    events = (Input * (2 * len(units)))()
    for i, unit in enumerate(units):
        for up in (0, 1):
            event = events[2 * i + up]
            event.kind = 1
            event.payload.keyboard = Keyboard(0, unit, 4 | (2 * up), 0, 0)
    return send_input(len(events), events, c.sizeof(Input)) == len(events)


def shortcut(messages):
    if not user.RegisterHotKey(None, 1, 0x4003, ord("D")):  # no repeat, Ctrl+Alt
        messages.put(("status", "Shortcut busy"))
        return
    msg = w.MSG()
    while user.GetMessageW(c.byref(msg), None, 0, 0) > 0:
        if msg.message == 0x0312:
            messages.put(("toggle", None))


class LiveMicrophone:
    def __init__(self, language, pause_ms, messages):
        import sounddevice as sd
        self.messages = messages
        self.audio = queue.Queue()
        self.error = ""
        self.captured = 0
        self.process = subprocess.Popen([str(ENGINE), language, "--stream", str(pause_ms), "--framed"], stdin=subprocess.PIPE,
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                        creationflags=subprocess.CREATE_NO_WINDOW)
        try:
            self.stream = sd.RawInputStream(samplerate=16000, channels=1, dtype="int16",
                                            callback=self.receive)
            self.stream.start()
        except BaseException:
            if hasattr(self, "stream"):
                self.stream.close()
            self.process.kill()
            self.process.communicate()
            raise
        threading.Thread(target=self.write_audio, daemon=True).start()
        threading.Thread(target=self.read_text, daemon=True).start()

    def receive(self, data, frames, timing, status):
        if status:
            self.error = str(status)
        self.captured += frames
        self.audio.put(bytes(data))

    def write_audio(self):
        try:
            while True:
                data = self.audio.get()
                if data is None:
                    break
                if isinstance(data, str):
                    marker = 0xffffffff if data == "en" else 0xfffffffe
                    self.process.stdin.write(marker.to_bytes(4, "little"))
                    self.process.stdin.flush()
                else:
                    for offset in range(0, len(data), 10240):
                        part = data[offset:offset + 10240]
                        self.process.stdin.write(len(part).to_bytes(4, "little") + part)
        except (OSError, ValueError) as exc:
            self.error = str(exc)
        finally:
            try:
                self.process.stdin.close()
            except OSError:
                pass

    def read_text(self):
        try:
            for line in self.process.stdout:
                line = line.decode("utf-8").rstrip("\r\n")
                if line.startswith("T"):
                    self.messages.put(("result", line[1:]))
                elif line.startswith("P"):
                    self.messages.put(("progress", int(line[1:])))
            error = self.process.stderr.read().decode("utf-8", errors="replace").strip()
            code = self.process.wait()
            self.messages.put(("done", self.error or (error or "Recognition failed" if code else "")))
        except Exception as exc:
            self.messages.put(("done", str(exc)))

    def stop(self):
        try:
            self.stream.stop()
        finally:
            try:
                self.stream.close()
            finally:
                self.audio.put(None)


class Widget:
    def __init__(self):
        self.root = tk.Tk()
        self.root.title("DeskDict")
        self.root.attributes("-topmost", True)
        self.root.resizable(False, False)
        self.root.configure(bg="#172331")
        panel = self.panel = tk.Frame(self.root, bg="#172331", padx=14, pady=12)
        panel.pack(fill="both", expand=True)
        header = tk.Frame(panel, bg="#172331")
        header.pack(fill="x")
        tk.Label(header, text="DeskDict", font=("Segoe UI", 12, "bold"),
                 fg="#f4f8fc", bg="#172331", anchor="w").pack(side="left")
        tk.Button(header, text="Dot", command=self.toggle_view, font=("Segoe UI", 9),
                  bg="#26394a", fg="#dceaf3", activebackground="#375064", activeforeground="white",
                  relief="flat", padx=7, bd=0).pack(side="right")
        tk.Label(panel, text="Offline dictation", font=("Segoe UI", 9),
                 fg="#b4c4d5", bg="#172331", anchor="w").pack(fill="x", pady=(0, 10))
        self.record = tk.Button(panel, text="Record", command=self.toggle, font=("Segoe UI", 10, "bold"),
                                bg="#287e82", fg="white", activebackground="#35999b", activeforeground="white",
                                relief="flat", padx=12, pady=6)
        self.record.pack(fill="x", pady=(0, 10))
        row = tk.Frame(panel, bg="#172331")
        row.pack(fill="x")
        self.language = tk.Button(row, text="Auto", command=self.switch, width=9, relief="flat",
                                  bg="#26394a", fg="#f4f8fc", activebackground="#375064",
                                  activeforeground="white", disabledforeground="#8294a4", pady=4)
        self.language.pack(side="left")
        self.copy = tk.Button(row, text="Copy", command=self.copy_last, state="disabled", width=7, relief="flat",
                              bg="#26394a", fg="#f4f8fc", activebackground="#375064",
                              activeforeground="white", disabledforeground="#8294a4", pady=4)
        self.copy.pack(side="right")
        settings = tk.Frame(panel, bg="#172331")
        settings.pack(fill="x", pady=(12, 0))
        tk.Label(settings, text="Pause (seconds)", font=("Segoe UI", 9), fg="#e1ebf3",
                 bg="#172331").pack(side="left")
        self.pause = ttk.Combobox(settings, values=("0.2", "0.3", "0.5", "1", "2", "3"), width=4, state="readonly")
        self.pause.set("1")
        self.pause.pack(side="right")
        tk.Label(panel, text="Ctrl+Alt+D  ·  Start / Stop\nDot: click to record · right-click to open", font=("Segoe UI", 8),
                 fg="#b4c4d5", bg="#172331", anchor="w", justify="left", wraplength=210).pack(fill="x", pady=(10, 0))
        self.status = tk.StringVar(value="Ready")
        tk.Label(panel, textvariable=self.status, font=("Segoe UI", 9), fg="#b4c4d5", bg="#172331",
                 anchor="w", justify="left", width=24, wraplength=205).pack(fill="x", pady=(12, 0))
        self.dot = tk.Canvas(self.root, width=44, height=44, bg="#010203", highlightthickness=0, cursor="hand2")
        self.dot_images = {name: tk.PhotoImage(data=dot_image(color)) for name, color in (
            ("idle", (40, 126, 130)), ("recording", (200, 79, 91)), ("processing", (200, 132, 43)))}
        self.dot_circle = self.dot.create_image(22, 22, image=self.dot_images["idle"])
        self.dot.bind("<ButtonPress-1>", self.start_drag)
        self.dot.bind("<B1-Motion>", self.drag_dot)
        self.dot.bind("<ButtonRelease-1>", self.end_drag)
        self.dot.bind("<Button-3>", lambda event: self.toggle_view())
        self.mini = False
        self.dot_position = None
        self.position_timer = None
        self.root.update_idletasks()
        rect = w.RECT()
        if not work_area(0x0030, 0, c.byref(rect), 0):
            rect = w.RECT(0, 0, self.root.winfo_screenwidth(), self.root.winfo_screenheight())
        x, y = dock_position(rect, self.root.winfo_reqwidth(), self.root.winfo_reqheight())
        self.root.geometry(f"{x:+d}{y:+d}")
        self.hwnd = ancestor(self.root.winfo_id(), 2)
        set_style(self.hwnd, -20, style(self.hwnd, -20) | 0x08000000)  # WS_EX_NOACTIVATE
        self.mic = self.destination = None
        self.busy = False
        self.status.trace_add("write", lambda *_: self.update_dot())
        self.last = ""
        self.messages = queue.Queue()
        threading.Thread(target=shortcut, args=(self.messages,), daemon=True).start()
        self.root.protocol("WM_DELETE_WINDOW", self.close)
        self.poll()

    def update_dot(self):
        state = "processing" if self.busy else "recording" if self.mic else "idle"
        self.dot.itemconfig(self.dot_circle, image=self.dot_images[state])

    def start_drag(self, event):
        if self.position_timer is not None:
            self.root.after_cancel(self.position_timer)
            self.position_timer = None
        self.drag_start = (event.x_root, event.y_root, self.root.winfo_x(), self.root.winfo_y())
        self.dragging = False

    def drag_dot(self, event):
        px, py, x, y = self.drag_start
        dx, dy = event.x_root - px, event.y_root - py
        if abs(dx) >= 5 or abs(dy) >= 5:
            self.dragging = True
        if self.dragging:
            self.dot_position = (x + dx, y + dy)
            set_position(self.hwnd, None, *self.dot_position, 0, 0, 0x0015)

    def end_drag(self, event):
        if not self.dragging:
            self.toggle()

    def toggle_view(self):
        if self.position_timer is not None:
            self.root.after_cancel(self.position_timer)
        self.mini = not self.mini
        if self.mini:
            self.panel.pack_forget()
            self.root.overrideredirect(True)
            self.root.configure(bg="#010203")
            self.root.attributes("-transparentcolor", "#010203")
            self.dot.pack()
        else:
            self.dot.pack_forget()
            self.root.attributes("-transparentcolor", "")
            self.root.configure(bg="#172331")
            self.root.overrideredirect(False)
            self.panel.pack(fill="both", expand=True)
        self.root.geometry("")
        self.root.update_idletasks()
        rect = w.RECT()
        if not work_area(0x0030, 0, c.byref(rect), 0):
            rect = w.RECT(0, 0, self.root.winfo_screenwidth(), self.root.winfo_screenheight())
        width, height = self.root.winfo_reqwidth(), self.root.winfo_reqheight()
        x, y = self.dot_position if self.mini and self.dot_position is not None else dock_position(rect, width, height)
        self.root.geometry(f"{width}x{height}")
        self.root.update_idletasks()
        self.hwnd = ancestor(self.root.winfo_id(), 2)
        set_style(self.hwnd, -20, style(self.hwnd, -20) | 0x08000000)
        set_position(self.hwnd, None, x, y, 0, 0, 0x0015)
        self.position_timer = self.root.after(75, lambda: set_position(self.hwnd, None, x, y, 0, 0, 0x0015))
        self.update_dot()

    def switch(self):
        choices = ("Auto", "English", "فارسی")
        self.language.config(text=choices[(choices.index(self.language["text"]) + 1) % len(choices)])

    def copy_last(self):
        self.root.clipboard_clear()
        self.root.clipboard_append(self.last)
        self.status.set("Copied")

    def toggle(self):
        if self.busy:
            return
        if self.mic is None:
            self.destination = target()
            try:
                selected = self.language["text"]
                lang, fallback = (keyboard_language(self.destination) if selected == "Auto"
                                  else ("en" if selected == "English" else "fa", False))
                self.mic = LiveMicrophone(lang, int(float(self.pause.get()) * 1000), self.messages)
            except Exception as exc:
                self.status.set(str(exc))
                return
            self.session_text = ""
            self.failed_insert = False
            self.auto_language = selected == "Auto"
            self.active_language = lang
            self.record.config(text="Stop")
            self.language.config(state="disabled")
            self.pause.config(state="disabled")
            self.status.set("Listening: " + ("فارسی" if lang == "fa" else "English") +
                            (" (fallback)" if fallback else ""))
            return
        self.busy = True
        self.record.config(state="disabled")
        self.status.set("Transcribing…")
        try:
            self.mic.stop()
        except Exception as exc:
            self.mic.error = str(exc)
            self.status.set(str(exc))

    def poll(self):
        while not self.messages.empty():
            action, value = self.messages.get_nowait()
            if action == "toggle":
                self.toggle()
            elif action == "status":
                self.status.set(value)
            elif action == "result" and value:
                self.session_text += value
                self.last = self.session_text
                self.copy.config(state="normal")
                ok = (not self.failed_insert and self.destination and self.destination[0] != self.hwnd and
                      self.destination == target() and insert(value))
                self.failed_insert = not ok
                if not self.busy:
                    self.status.set("Sent" if ok else "Use Copy")
            elif action == "progress" and self.busy and self.mic:
                remaining = max(0, self.mic.captured - value) / 16000
                self.status.set(f"Finishing: {remaining:.1f}s audio left")
            elif action == "done":
                if self.mic and not self.busy:
                    try:
                        self.mic.stop()
                    except Exception:
                        pass
                self.mic = None
                self.busy = False
                self.language.config(state="normal")
                self.pause.config(state="readonly")
                self.record.config(text="Record", state="normal")
                if value:
                    self.status.set(value)
                elif not self.session_text:
                    self.status.set("No speech")
                else:
                    self.status.set("Use Copy" if self.failed_insert else "Sent")
        if self.mic and not self.busy and self.auto_language:
            lang, fallback = keyboard_language(self.destination)
            if lang != self.active_language:
                self.mic.audio.put(lang)
                self.active_language = lang
                if not self.failed_insert:
                    self.status.set("Listening: " + ("فارسی" if lang == "fa" else "English") +
                                    (" (fallback)" if fallback else ""))
        self.root.after(40, self.poll)

    def close(self):
        try:
            if self.mic:
                self.mic.stop()
        finally:
            self.root.destroy()


if __name__ == "__main__":
    Widget().root.mainloop()
