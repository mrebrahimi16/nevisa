import unittest
from resource_monitor import SampleSummary


class SummaryTests(unittest.TestCase):
    def test_accumulates_cpu_and_peak_tree_memory(self):
        summary = SampleSummary()
        summary.add({10: (1.0, 100), 11: (0.5, 30)})
        summary.add({10: (1.5, 80), 11: (0.8, 70)})
        summary.add({10: (1.7, 60)})
        self.assertAlmostEqual(summary.cpu_seconds, 1.0)
        self.assertEqual(summary.peak_working_set, 150)
        self.assertEqual(summary.samples, 3)


if __name__ == "__main__":
    unittest.main()
