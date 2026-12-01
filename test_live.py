import base64
import queue
import io
import struct
import sys
import unittest
from unittest.mock import MagicMock, Mock, PropertyMock, patch
import zlib

import core
import windows_widget as widget


class LiveWidgetTests(unittest.TestCase):
    def test_microphone_refreshes_when_no_default_device_was_cached(self):
        sounddevice = MagicMock()
        type(sounddevice.default).device = PropertyMock(side_effect=[(-1, -1), (2, 3)])
        with patch.dict(sys.modules, {"sounddevice": sounddevice}):
            callback = Mock()
            self.assertIs(core.input_stream(callback), sounddevice.RawInputStream.return_value)
        sounddevice._terminate.assert_called_once_with()
        sounddevice._initialize.assert_called_once_with()
        sounddevice.RawInputStream.assert_called_once_with(samplerate=16000, channels=1, dtype="int16", callback=callback)

    def test_missing_microphone_has_actionable_error(self):
        sounddevice = MagicMock()
        sounddevice.default.device = (-1, -1)
        with patch.dict(sys.modules, {"sounddevice": sounddevice}):
            with self.assertRaisesRegex(RuntimeError, "No default microphone"):
                core.input_stream(Mock())
        sounddevice.RawInputStream.assert_not_called()

    @patch.object(widget.os, "startfile")
    def test_sound_settings_button_opens_windows_sound_settings(self, startfile):
        self.app.open_sound_settings()
        startfile.assert_called_once_with("ms-settings:sound")

    @patch.object(widget.os, "startfile", side_effect=OSError("Cannot open settings"))
    def test_sound_settings_error_is_shown(self, startfile):
        self.app.open_sound_settings()
        self.app.status.set.assert_called_with("Cannot open settings")

    def test_dock_uses_work_area_and_stays_on_screen(self):
        self.assertEqual(widget.dock_position(widget.w.RECT(0, 0, 1920, 1040), 220, 200), (1688, 420))
        self.assertEqual(widget.dock_position(widget.w.RECT(0, 0, 100, 100), 220, 200), (0, 0))

    def test_dot_color_reflects_recording_state(self):
        self.app.dot = Mock()
        self.app.dot_circle = 1
        self.app.dot_images = {name: name for name in ("idle", "recording", "processing")}
        for mic, busy, image in ((None, False, "idle"), (Mock(), False, "recording"),
                                 (Mock(), True, "processing")):
            self.app.mic, self.app.busy = mic, busy
            self.app.update_dot()
            self.app.dot.itemconfig.assert_called_with(1, image=image)

    def test_dot_image_has_antialiased_edges(self):
        data = base64.b64decode(widget.dot_image((40, 126, 130)))
        offset = data.index(b"IDAT")
        size = struct.unpack(">I", data[offset - 4:offset])[0]
        pixels = zlib.decompress(data[offset + 4:offset + 4 + size])
        alphas = [pixels[y * 177 + 1 + x * 4 + 3] for y in range(44) for x in range(44)]
        self.assertIn(0, alphas)
        self.assertIn(255, alphas)
        self.assertTrue(any(0 < alpha < 255 for alpha in alphas))

    @patch.object(widget, "set_position")
    def test_drag_moves_dot_without_starting_recording(self, set_position):
        self.app.position_timer = None
        self.app.root.winfo_x.return_value = 100
        self.app.root.winfo_y.return_value = 200
        self.app.toggle = Mock()
        self.app.start_drag(Mock(x_root=110, y_root=210))
        self.app.drag_dot(Mock(x_root=60, y_root=220))
        self.app.end_drag(Mock())
        set_position.assert_called_once_with(self.app.hwnd, None, 50, 210, 0, 0, 0x0015)
        self.app.toggle.assert_not_called()
        self.assertEqual(self.app.dot_position, (50, 210))

    def test_click_starts_recording(self):
        self.app.position_timer = None
        self.app.root.winfo_x.return_value = 100
        self.app.root.winfo_y.return_value = 200
        self.app.toggle = Mock()
        self.app.start_drag(Mock(x_root=110, y_root=210))
        self.app.end_drag(Mock())
        self.app.toggle.assert_called_once_with()

    @patch.object(widget, "user")
    def test_shortcut_registers_ctrl_alt_d(self, user):
        user.RegisterHotKey.return_value = 1
        user.GetMessageW.return_value = 0
        widget.shortcut(queue.Queue())
        user.RegisterHotKey.assert_called_once_with(None, 1, 0x4003, ord("D"))

    def setUp(self):
        self.app = widget.Widget.__new__(widget.Widget)
        self.app.root = Mock()
        self.app.record = Mock()
        self.app.language = MagicMock()
        self.app.pause = Mock()
        self.app.copy = Mock()
        self.app.status = Mock()
        self.app.messages = queue.Queue()
        self.app.destination = (1, 2)
        self.app.hwnd = 99
        self.app.mic = Mock()
        self.app.busy = True
        self.app.last = "old transcript"
        self.app.session_text = ""
        self.app.failed_insert = False

    @patch.object(widget, "insert", return_value=True)
    @patch.object(widget, "target", return_value=(1, 2))
    def test_chunks_insert_in_order_and_stop_finishes(self, target, insert):
        for message in (("result", "Hello"), ("result", " world."), ("done", "")):
            self.app.messages.put(message)
        self.app.poll()
        self.assertEqual([call.args[0] for call in insert.call_args_list], ["Hello", " world."])
        self.assertEqual(self.app.last, "Hello world.")
        self.assertIsNone(self.app.mic)
        self.assertFalse(self.app.busy)
        self.app.status.set.assert_called_with("Sent")

    @patch.object(widget, "insert", return_value=True)
    @patch.object(widget, "target", side_effect=[(1, 2), (3, 4)])
    def test_focus_loss_keeps_complete_transcript_without_resuming_insertion(self, target, insert):
        self.app.busy = False
        for text in ("One", " two", " three"):
            self.app.messages.put(("result", text))
        self.app.poll()
        insert.assert_called_once_with("One")
        self.assertEqual(self.app.last, "One two three")
        self.app.status.set.assert_called_with("Use Copy")

    def test_silence_preserves_previous_copy(self):
        self.app.messages.put(("done", ""))
        self.app.poll()
        self.assertEqual(self.app.last, "old transcript")
        self.app.status.set.assert_called_with("No speech")

    def test_reader_delivers_results_before_done(self):
        mic = widget.LiveMicrophone.__new__(widget.LiveMicrophone)
        mic.messages = queue.Queue()
        mic.error = ""
        mic.process = Mock()
        mic.process.stdout = iter([b"THello\n", b"P16000\n", b"Lfa\n", b"T world.\n"])
        mic.process.stderr = io.BytesIO()
        mic.process.wait.return_value = 0
        mic.read_text()
        self.assertEqual([mic.messages.get_nowait() for _ in range(5)],
                         [("result", "Hello"), ("progress", 16000), ("language", "fa"),
                          ("result", " world."), ("done", "")])

    def test_finishing_progress_and_done_restore_status(self):
        self.app.mic.captured = 80000
        self.app.session_text = "Hello"
        self.app.messages.put(("progress", 48000))
        self.app.poll()
        self.app.status.set.assert_called_with("Finishing: 2.0s audio left")
        self.app.messages.put(("done", ""))
        self.app.poll()
        self.app.status.set.assert_called_with("Sent")

    @patch.object(widget, "LiveMicrophone")
    @patch.object(widget, "target", return_value=(1, 2))
    def test_record_uses_selected_pause(self, target, microphone):
        self.app.busy = False
        self.app.mic = None
        self.app.language.__getitem__ = Mock(return_value="English")
        self.app.pause.get.return_value = "0.2"
        self.app.toggle()
        microphone.assert_called_once_with("en", 200, self.app.messages)

    @patch.object(widget, "LiveMicrophone")
    @patch.object(widget, "target", return_value=(1, 2))
    def test_auto_language_is_selected_at_record_start(self, target, microphone):
        self.app.busy = False
        self.app.mic = None
        self.app.language.__getitem__.return_value = "Auto"
        self.app.pause.get.return_value = "1"
        self.app.toggle()
        microphone.assert_called_once_with("auto", 1000, self.app.messages)
        self.app.status.set.assert_called_with("Listening: Auto")

    def test_recognizer_reports_language_changes_while_recording(self):
        self.app.busy = False
        self.app.messages.put(("language", "fa"))
        self.app.poll()
        self.app.status.set.assert_called_with("Detected: فارسی")

    def test_audio_and_language_changes_keep_queue_order(self):
        mic = widget.LiveMicrophone.__new__(widget.LiveMicrophone)
        mic.audio = queue.Queue()
        mic.error = ""
        mic.process = Mock()
        for item in (b"\x01\x00", "fa", b"\x02\x00", None):
            mic.audio.put(item)
        mic.write_audio()
        self.assertEqual([call.args[0] for call in mic.process.stdin.write.call_args_list],
                         [b"\x02\0\0\0\x01\0", b"\xfe\xff\xff\xff", b"\x02\0\0\0\x02\0"])


if __name__ == "__main__":
    unittest.main()
