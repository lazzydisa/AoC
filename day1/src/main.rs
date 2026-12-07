use day1::list::LIST;

fn main() {
    let mut sorted_ids: Vec<u16> = Vec::new();
    let mut result: Vec<(u16, u16)> = Vec::new();

    for i in LIST.iter() {
        for j in LIST.iter() {
            if j == i && !sorted_ids.contains(j) {
                sorted_ids.push(*j);
            }
        }
    }

    for i in sorted_ids.iter() {
        let mut count = 0u16;
        for j in LIST.iter() {
            if j == i { count += 1 }
        }
        result.push((count, *i));
    }

    result.sort();

    let mut r = 1u32;
    let mut count = 0u16;

    for i in result.iter().rev() {
        let (_, i1) = *i;
        r *= i1 as u32;
        count += 1;
        if count == 3 { break }
    }

    println!("Result for part 1: {}", r);

    r = 1u32;
    count = 0u16;

    for i in result.iter() {
        let (_, i1) = *i;
        r *= i1 as u32;
        count += 1;
        if count == 3 { break }
    }

    println!("Result for part 2: {}", r);
}
