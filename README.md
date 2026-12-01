## Advent of Code
My attempts to learn Rust with Advent of Code challenges.
I have built a harness that handles:
- Fetching/caching input data for each challenge
- Scaffolding daily files for each challenge
- Running and testing solutions for each day
The harness aims to streamline the process of solving Advent of Code challenges in Rust, allowing me to focus on problem-solving rather than setup and boilerplate code.
The repository is structured to reflect the yearly and daily organization of the challenges, making it easy to navigate and locate specific problems and solutions.

## Example Structure
```text
aoc/
├── .env                  # Stores AOC_SESSION="your_cookie_here"
├── inputs/               # Git-ignored! Never commit your personal inputs
│   ├── 2026_01.txt
│   └── 2026_01_sample.txt
├── solutions/
│   └── y2026/
│       ├── day01.py      # Or .rs, .ts, .go, etc.
│       └── day02.py
└── run.py                # Your CLI runner & scaffolder
```
## Core Features
- Input Downloading and Caching:
  Grab your session cookie from your browser's DevTools and store it in the `.env` file to enable automatic input downloading.
  Important: Always set a custom User-Agent header (e.g., `https://github.com by your@email.com`) per AoC's automation guidelines, and never hammer the endpoint in a loop.
- Daily File Scaffolding:
    Generates day01.py from a template containing parse(), part1(), and part2() functions.
	Creates an empty 2026_01_sample.txt for you to paste the example from the puzzle description.
- Test vs. Real Flag
  Defaults to running against the sample inputu first so your can verify your solution against the example before running it on the real input.

- High Precision Timing:
  Wrap parse(), part1(), and part2() calls with high-precision timing to measure the execution time of each stage accurately. Use monotonic timers to avoid issues with system clock changes. The goal is to examine whether the bottleneck lies in parsing, part1, or part2, helping to optimize performance effectively.