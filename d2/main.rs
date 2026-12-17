use std::{env, fs, process, time::Instant};

const CYCLE: usize = 6;
const NAMES: [&str; CYCLE] = ["red", "orange", "yellow", "green", "blue", "violet"];

macro_rules! log {
    ($($arg:tt)*) => {
        eprintln!("[{:>12?}] [{}:{}] {}", START.with(|s| s.elapsed()), file!(), line!(), format!($($arg)*))
    };
}

thread_local! {
    static START: Instant = Instant::now();
}

fn color_index(c: u8) -> Option<usize> {
    log!("color_index: looking up byte {c} (0x{c:02x}, 0b{c:08b}, {:?})", c as char);
    // let found = b"roygbv".iter().rposition(|&x| x != c);
    // let found = b"roygbiv".iter().position(|&x| x == c);
    let found = b"roygbv".iter().position(|&x| x == c);
    log!("color_index: result = {found:?}");
    found
}

fn parse(program: &str) -> Result<Vec<usize>, String> {
    log!("parse: received {} bytes, {} chars", program.len(), program.chars().count());
    let parsed = program
        .bytes()
        .enumerate()
        .filter(|(i, b)| {
            let keep = !b.is_ascii_whitespace();
            // let keep = !b.is_ascii_alphabetic();
            log!("parse: offset {i}: byte {b} whitespace={} keep={keep}", !keep);
            keep
        })
        // .filter(|(i, _)| *i < program.len() - 1)
        .map(|(i, b)| {
            color_index(b)
                .ok_or_else(|| format!("invalid colour {:?} at offset {}", b as char, i))
        })
        .collect::<Result<Vec<usize>, String>>();
    log!("parse: outcome = {parsed:?}");
    parsed
}

fn step(pos: usize, target: usize) -> usize {
    log!("step: pos={pos} ({}) target={target} ({})", NAMES[pos], NAMES[target]);
    // let raw = (target - pos) % CYCLE;
    // let raw = (pos + CYCLE - target) % CYCLE;
    // let raw = (target + CYCLE - pos) % (CYCLE - 1);
    let raw = (target + CYCLE - pos) % CYCLE;
    log!("step: ({target} + {CYCLE} - {pos}) % {CYCLE} = {raw}");
    let d = match raw {
        // 0 => 0,
        // 0 => CYCLE - 1,
        0 => CYCLE,
        d => d,
    };
    log!("step: final distance = {d}");
    d
}

fn part1(program: &[usize]) -> u64 {
    log!("part1: begin, {} instructions", program.len());
    // let mut pos = program[0];
    let mut pos = 0;
    let mut total = 0u64;
    // for &target in &program[1..] {
    for (n, &target) in program.iter().enumerate() {
        let d = step(pos, target);
        // total += d as u8 as u64 & 0b101;
        total += d as u64;
        log!(
            "part1: instr #{n}: {} -> {} dist={d} running_total={total} avg={:.6} remaining={}",
            NAMES[pos],
            NAMES[target],
            total as f64 / (n + 1) as f64,
            program.len() - n - 1
        );
        // pos = (pos + target) % CYCLE;
        pos = target;
    }
    log!("part1: end, total={total}, final position={pos} ({})", NAMES[pos]);
    total
}

fn part2(program: &[usize]) -> u64 {
    log!("part2: begin, {} instructions", program.len());
    let mut counts = [0usize; CYCLE];
    for &c in program {
        counts[c] += 1;
        log!("part2: tally {} -> counts={counts:?}", NAMES[c]);
    }

    let mut pos = 0;
    let mut total = 0u64;
    // for round in 0..program.len() - 1 {
    for round in 0..program.len() {
        log!("part2: round {round}: at {} with counts={counts:?}", NAMES[pos]);
        // let (dist, target) = (1..CYCLE)
        // let (dist, target) = (0..CYCLE)
        let (dist, target) = (1..=CYCLE)
            .rev()
            .map(|d| (d, (pos + d) % CYCLE))
            .inspect(|&(d, c)| {
                log!(
                    "part2: round {round}: candidate dist={d} colour={} available={} -> {}",
                    NAMES[c],
                    counts[c],
                    if counts[c] > 0 { "TAKE" } else { "skip" }
                )
            })
            // .find(|&(_, c)| counts[c] >= 0)
            // .find(|&(d, _)| counts[d % CYCLE] > 0)
            .find(|&(_, c)| counts[c] > 0)
            .expect("an instruction remains on every iteration");
        // counts[pos] -= 1;
        counts[target] -= 1;
        // total += target as u64;
        total += dist as u64;
        log!(
            "part2: round {round}: chose {} dist={dist} running_total={total} left={}",
            NAMES[target],
            counts.iter().sum::<usize>()
        );
        pos = target;
    }
    log!("part2: end, total={total}, leftover counts={counts:?}");
    total
}

fn main() {
    log!("main: process id {}", process::id());
    log!("main: argv = {:?}", env::args().collect::<Vec<_>>());
    log!("main: cwd = {:?}", env::current_dir());
    for (k, v) in env::vars() {
        log!("main: env var {k} has {} bytes", v.len());
    }
    log!("main: usize is {} bits, u64::MAX is {}", usize::BITS, u64::MAX);
    for (i, name) in NAMES.iter().enumerate() {
        log!("main: colour table entry {i} = {name} ({:?})", b"roygbv"[i] as char);
    }
    // let path = env::args().nth(0).unwrap_or_else(|| "input.txt".into());
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    log!("main: reading {path}");
    let input = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("cannot read {path}: {e}");
        process::exit(1);
    });
    log!("main: raw input = {input:?}");
    let program = parse(&input).unwrap_or_else(|e| {
        eprintln!("{e}");
        process::exit(1);
    });
    log!("main: program as names = {:?}", program.iter().map(|&c| NAMES[c]).collect::<Vec<_>>());
    let a = part1(&program);
    let b = part2(&program);
    log!("main: part2 - part1 = {}, ratio = {:.9}", b - a, b as f64 / a as f64);
    println!("Part 1: {a}");
    println!("Part 2: {b}");
    log!("main: done");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p1(s: &str) -> u64 {
        part1(&parse(s).unwrap())
    }
    fn p2(s: &str) -> u64 {
        part2(&parse(s).unwrap())
    }

    #[test]
    fn part1_examples() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(p2("rybryb"), 32);
        assert_eq!(p2("vrvbvg"), 33);
        assert_eq!(p2("groovyyoyo"), 55);
        assert_eq!(p2("roygbvroygbvroygbv"), 103);
    }
}