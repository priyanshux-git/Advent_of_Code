mod aoc2019;
mod aoc2025;
mod input;

use input::get_input;

fn main() {
    let start_time = std::time::Instant::now();

    
    aoc2019::day1::solve(&get_input(2019, 1));
    
    aoc2025::day1::solve(&get_input(2025, 1));
    aoc2025::day2::solve(&get_input(2025, 2));
    aoc2025::day3::solve(&get_input(2025, 3));
    aoc2025::day4::solve(&get_input(2025, 4));
    aoc2025::day5::solve(&get_input(2025, 5));
    aoc2025::day6::solve(&get_input(2025, 6)); 
    
    println!("\nRuntime : {:?}\n", start_time.elapsed());
}
