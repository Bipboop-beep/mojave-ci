"""Run with python3 scripts/test-replay-goodsprings.py. No game required."""
import contextlib
import io
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch

replay = runpy.run_path(str(Path(__file__).with_name("replay-goodsprings.py")))


class ReplayTests(unittest.TestCase):
    def test_console_timing(self):
        self.assertEqual(list(replay["console"](400, "a")),
                         ["400:29:3", "410:1e:2", "416:1c:3", "428:29:3"])

    def test_count_pixels_once_and_ignore_alpha(self):
        left = [0, 0x010203, 0xffffff]
        right = [0xff000000, 0x040608, 0x000000]
        self.assertEqual(replay["difference"](left, right), (2, 255))

    def test_equal_captures_skip_the_scan(self):
        class Unscannable:
            def __iter__(self):
                raise AssertionError("an equal capture was scanned")

        capture = Unscannable()
        self.assertEqual(replay["difference"](capture, capture), (0, 0))

    def test_short_capture(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "short.bmp"
            path.write_bytes(b"BM")
            with self.assertRaises(ValueError):
                replay["pixels"](path)

    def test_late_repeat_mismatch_suppresses_results(self):
        def pixels(path):
            return [int("repeat" in path.parts and path.name.endswith("2300.bmp"))]

        output = io.StringIO()
        compare = replay["compare"]
        with patch.dict(compare.__globals__, pixels=pixels), contextlib.redirect_stdout(output):
            with self.assertRaisesRegex(RuntimeError, "2300"):
                compare(Path("fixture"))
        self.assertEqual(output.getvalue(), "")


if __name__ == "__main__":
    unittest.main()
