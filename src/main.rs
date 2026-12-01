mod input;

use input::get_input;

include!(concat!(env!("OUT_DIR"), "/solutions.rs"));

const USAGE: &str = "\
Usage:
  cargo run                    Run all solutions
  cargo run -- all             Run all solutions
  cargo run -- latest          Run only the latest solution
  cargo run -- <year>          Run all solutions for <year> (e.g. 2025)
  cargo run -- <year> <day>    Run a specific day (e.g. 2025 6)";

fn select_solutions<'a>(
    solutions: &'a [Solution],
    args: &[String],
) -> Result<Vec<&'a Solution>, String> {
    match args {
        [] => Ok(solutions.iter().collect()),
        [arg] if arg == "all" => Ok(solutions.iter().collect()),
        [arg] if arg == "latest" => solutions
            .last()
            .map(|s| vec![s])
            .ok_or_else(|| "No solutions found in src/aoc*/day*.rs".to_string()),
        [year_str] => {
            let year: u16 = year_str
                .parse()
                .map_err(|_| format!("Invalid year '{year_str}'"))?;
            let matched: Vec<_> = solutions.iter().filter(|s| s.year == year).collect();
            if matched.is_empty() {
                return Err(format!("No solutions found for year {year}"));
            }
            Ok(matched)
        }
        [year_str, day_str] => {
            let year: u16 = year_str
                .parse()
                .map_err(|_| format!("Invalid year '{year_str}'"))?;
            let day: u8 = day_str
                .parse()
                .map_err(|_| format!("Invalid day '{day_str}'"))?;
            let matched: Vec<_> = solutions
                .iter()
                .filter(|s| s.year == year && s.day == day)
                .collect();
            if matched.is_empty() {
                return Err(format!("No solution found for year {year} day {day}"));
            }
            Ok(matched)
        }
        _ => Err("Too many arguments".to_string()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(args.as_slice(), [arg] if arg == "-h" || arg == "--help" || arg == "help") {
        println!("{USAGE}");
        return;
    }

    let selected = match select_solutions(SOLUTIONS, &args) {
        Ok(list) => list,
        Err(err) => {
            eprintln!("Error: {err}\n\n{USAGE}");
            std::process::exit(1);
        }
    };

    if selected.is_empty() {
        eprintln!(
            "No solutions found. Add a file like src/aoc2025/day1.rs with `pub fn solve(input: &str)`."
        );
        return;
    }

    let start_time = std::time::Instant::now();

    for solution in selected {
        (solution.solve)(&get_input(solution.year, solution.day));
    }

    println!("\nRuntime : {:?}\n", start_time.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noop(_: &str) {}

    fn sample_solutions() -> Vec<Solution> {
        vec![
            Solution {
                year: 2019,
                day: 1,
                solve: noop,
            },
            Solution {
                year: 2025,
                day: 1,
                solve: noop,
            },
            Solution {
                year: 2025,
                day: 6,
                solve: noop,
            },
        ]
    }

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| (*x).to_string()).collect()
    }

    #[test]
    fn selects_all_and_latest() {
        let solutions = sample_solutions();
        assert_eq!(select_solutions(&solutions, &[]).unwrap().len(), 3);
        assert_eq!(select_solutions(&solutions, &s(&["all"])).unwrap().len(), 3);

        let latest = select_solutions(&solutions, &s(&["latest"])).unwrap();
        assert_eq!(latest.len(), 1);
        assert_eq!((latest[0].year, latest[0].day), (2025, 6));
    }

    #[test]
    fn selects_by_year_and_day() {
        let solutions = sample_solutions();
        let y2025 = select_solutions(&solutions, &s(&["2025"])).unwrap();
        assert_eq!(y2025.len(), 2);

        let d6 = select_solutions(&solutions, &s(&["2025", "6"])).unwrap();
        assert_eq!(d6.len(), 1);
        assert_eq!((d6[0].year, d6[0].day), (2025, 6));
    }

    #[test]
    fn reports_missing_or_invalid_args() {
        let solutions = sample_solutions();
        assert!(select_solutions(&solutions, &s(&["2024"])).is_err());
        assert!(select_solutions(&solutions, &s(&["2025", "7"])).is_err());
        assert!(select_solutions(&solutions, &s(&["abc"])).is_err());
        assert!(select_solutions(&solutions, &s(&["2025", "6", "extra"])).is_err());
    }
}
