# Windows resource measurement

Run `resource_monitor.py --pid PID --seconds 60` with the existing Python environment after starting DeskDict. The PID must be the outer DeskDict process so the tool includes its children, including the recognition engine. The JSON reports the sum of sampled process working sets and CPU time across the tree. CPU percent is relative to one logical core and may exceed 100%.

Compare builds over equal durations and with the same model, language, pause setting, microphone and audio. Measure idle and recording separately; use the same prerecorded audio played into the same virtual or physical input for repeatable recording tests. Record Windows version, hardware and process IDs with results. Run several trials. GUI state, model loading, other system activity and recognition accuracy can affect the comparison.

Working-set sums can count shared pages more than once. Sampling is once per second, so short-lived processes and peaks between samples may be missed. CPU time used before a newly observed child is sampled is excluded. Treat these numbers as comparative measurements, not exact total memory use or a formal benchmark.

The Rust GUI port is not yet available, so this tool alone cannot establish that the port uses fewer resources.
