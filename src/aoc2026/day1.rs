pub fn solve(input: &str) {
    let ids = input.lines();

    let mut id_count = [0; 1000];

    for id in ids {
        id_count[id.parse::<usize>().unwrap()] += 1;
    }

    let mut m1 = 0;
    let mut m2 = 1;
    let mut m3 = 2;

    // for part-2
    let mut mn1 = 999;
    let mut mn2 = 999;
    let mut mn3 = 999;

    for i in 3..1000 {
        if id_count[i] != 0 {
            if id_count[i] >= id_count[m3] {
                m1 = m2;
                m2 = m3;
                m3 = i;
            } else if id_count[i] >= id_count[m2] {
                m1 = m2;
                m2 = i;
            } else if id_count[i] >= id_count[m1] {
                m1 = i;
            }
            // for part-2
            if id_count[i] <= id_count[mn3] {
                mn1 = mn2;
                mn2 = mn3;
                mn3 = i;
            } else if id_count[i] <= id_count[mn2] {
                mn1 = m2;
                mn2 = i;
            } else if id_count[i] <= id_count[mn1] {
                mn1 = i;
            }
        }
    }

    let part1 = m1 * m2 * m3;
    let part2 = mn1 * mn2 * mn3;

    print!("\naoc2026_day1 part-1 : {part1}\naoc2026_day1 part-2 : {part2}\n");
}
