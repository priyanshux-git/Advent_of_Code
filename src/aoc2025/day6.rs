pub fn solve(input: &str) {
    let mut worksheet: Vec<Vec<&str>> = Vec::new();
    
    for line in input.lines(){
        worksheet.push(line.split_whitespace().collect::<Vec<&str>>())
    }
        
    let cols = worksheet.get(0).unwrap().len();
    let rows = worksheet.len()-1;
    
    let mut ans_part1: u64 = 0;
    let mut ans_part2: u64 = 0;
    
    for i in 0..cols {
        let mut ans = 1u64;
        let is_add = if worksheet.get(rows).unwrap().get(i).unwrap() == &"+" {true} else {false};
        
        for j in 0..rows {
            let num: u64 = worksheet.get(j).unwrap().get(i).unwrap().parse().unwrap();
            
            if is_add{
                ans += num;
            } else {
                ans *= num;
            }
        }
        
        ans -= if is_add {1} else {0};
        ans_part1 += ans;
        
    }
    
    print!(
        "\naoc2025_day6 part-1 : {ans_part1}\naoc2025_day6 part-2 : {ans_part2}\n"
    );
}