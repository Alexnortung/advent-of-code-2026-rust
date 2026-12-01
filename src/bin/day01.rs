use std::collections::HashMap;
fn main() {
    let input = include_str!("../../inputs/day01.txt").trim();
    let mut map = HashMap::new();
    let numbers = input.split_whitespace().map(|x| x.parse().unwrap_or(0));

    for number in numbers {
        let count_option = map.get(&number);
        if let Some(count) = count_option {
            map.insert(number, count + 1);
        } else {
            map.insert(number, 1);
        }
    }

    // sorting is probably really slow, but it is fine if we need to get more than 3 numbers, then
    // this scales nicely.
    let mut entries: Vec<(i32, i32)> = map.into_iter().collect();
    entries.sort_by_key(|&(_, count)| count);
    println!("items {:?}", entries);
    let mut count_desc = entries.iter().rev();
    let num1 = count_desc.next().expect("Der skal altså være noget her");
    let num2 = count_desc.next().expect("Der skal altså være noget her");
    let num3 = count_desc.next().expect("Der skal altså være noget her");

    println!("num1: {:?}; num2: {:?}; num3: {:?}", num1, num2, num3);

    let result = num1.0 * num2.0 * num3.0;
    println!("Result most: {}", result);

    let num1_least = entries.get(0).expect("Der skal altså være noget her");
    let num2_least = entries.get(1).expect("Der skal altså være noget her");
    let num3_least = entries.get(2).expect("Der skal altså være noget her");
    let result_least = num1_least.0 * num2_least.0 * num3_least.0;
    println!(
        "least: num1: {:?}; num2: {:?}; num3: {:?}",
        num1_least, num2_least, num3_least
    );
    println!("Result least: {}", result_least);
}
