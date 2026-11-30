#!/usr/bin/python3
import os
import sys
import threading

# Mutter honors the XWayland non-activating and keep-above window hints.
os.environ["GDK_BACKEND"] = "x11"
import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gdk, Gio, GLib, Gtk
from core import Microphone, recognize


def insert(field, text):
    if field is None:
        return False
    states = field.get_state_set()
    if not all(states.contains(s) for s in (Atspi.StateType.FOCUSED, Atspi.StateType.EDITABLE)):
        return False
    if field.get_role() == Atspi.Role.PASSWORD_TEXT or not field.get_editable_text_iface():
        return False
    pos = Atspi.Text.get_caret_offset(field)
    if pos < 0 or Atspi.Text.get_n_selections(field):
        return False
    if not Atspi.EditableText.insert_text(field, pos, text, len(text.encode())):
        return False
    try:
        Atspi.Text.set_caret_offset(field, pos + len(text))
    except GLib.Error:
        pass
    return True


class Widget(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="io.github.deskdict.Widget",
                         flags=Gio.ApplicationFlags.HANDLES_COMMAND_LINE)
        self.field = self.target = self.mic = None
        self.busy = False
        self.last = ""

    def do_command_line(self, command):
        if not self.get_windows():
            self.build()
        if "--toggle" in command.get_arguments():
            self.toggle()
        return 0

    def build(self):
        self.window = Gtk.ApplicationWindow(application=self, title="DeskDict")
        self.window.set_keep_above(True)
        self.window.set_accept_focus(False)
        self.window.set_focus_on_map(False)
        self.window.set_resizable(False)
        self.window.set_border_width(6)
        self.window.connect("delete-event", self.close)
        box = Gtk.Box(spacing=5)
        self.window.add(box)
        self.record = self.button(box, "Record", self.toggle)
        self.language = self.button(box, "English", self.switch_language)
        self.copy = self.button(box, "Copy", self.copy_last)
        self.copy.set_sensitive(False)
        self.status = Gtk.Label(label="Ready")
        box.add(self.status)
        self.listener = Atspi.EventListener.new(self.focus_changed, None)
        self.listener.register("object:state-changed:focused")
        self.window.show_all()

    def button(self, box, label, action):
        widget = Gtk.Button(label=label)
        widget.set_focus_on_click(False)
        widget.connect("clicked", lambda _: action())
        box.add(widget)
        return widget

    def focus_changed(self, event, *_):
        if event.detail1:
            self.field = event.source
        elif self.field == event.source:
            self.field = None

    def switch_language(self):
        self.language.set_label("فارسی" if self.language.get_label() == "English" else "English")

    def copy_last(self):
        clipboard = Gtk.Clipboard.get(Gdk.SELECTION_CLIPBOARD)
        clipboard.set_text(self.last, -1)
        clipboard.store()
        self.status.set_text("Copied")

    def toggle(self):
        if self.busy:
            return
        if self.mic is None:
            try:
                self.mic = Microphone()
            except Exception as exc:
                self.message("Mic error", str(exc))
                return
            self.target = self.field
            self.language.set_sensitive(False)
            self.record.set_label("Stop")
            self.status.set_text("Listening")
            return
        self.busy = True
        mic, self.mic = self.mic, None
        self.record.set_sensitive(False)
        self.status.set_text("Transcribing…")
        lang = "en" if self.language.get_label() == "English" else "fa"

        def decode():
            try:
                text = recognize(mic.stop(), lang)
                GLib.idle_add(self.finish, text, "")
            except Exception as exc:
                GLib.idle_add(self.finish, "", str(exc))
        threading.Thread(target=decode, daemon=True).start()

    def message(self, short, detail):
        self.status.set_text(short)
        self.status.set_tooltip_text(detail)

    def finish(self, text, error):
        self.busy = False
        self.record.set_label("Record")
        self.record.set_sensitive(True)
        self.language.set_sensitive(True)
        if error:
            self.message("Error", error)
        elif not text:
            self.message("No speech", "Check the selected input device")
        else:
            self.last = text
            self.copy.set_sensitive(True)
            try:
                ok = self.field == self.target and insert(self.target, text)
            except (GLib.Error, RuntimeError):
                ok = False
            self.message("Inserted" if ok else "Use Copy", text)

    def close(self, *_):
        if self.mic:
            try:
                self.mic.stop().close()
            except Exception:
                pass
        return False


if __name__ == "__main__":
    if "GNOME" not in os.getenv("XDG_CURRENT_DESKTOP", "").upper().split(":"):
        sys.exit("The Linux widget requires GNOME. The CLI works independently.")
    sys.exit(Widget().run(sys.argv))
