use std::collections::HashMap;

fn has_no_leading_zero(word: &str) -> bool {
    !(word.len() > 1 && word.starts_with('0'))
}

fn try_calculation(calculation: &str, calculation_result: &str, result: HashMap<char, u8>) -> bool {
    let mut calculation_converted = calculation.to_string();
    let mut calculation_result_converted = calculation_result.to_string();
    for (letter, number) in result.clone() {
        calculation_converted = calculation_converted
            .replace(letter, &number.to_string())
            .to_string();
        calculation_result_converted = calculation_result_converted
            .replace(letter, &number.to_string())
            .to_string();
    }
    let calculation_items = calculation_converted.split(" + ");

    // Here for these two checks, valid means no leading zero for word longer than one character
    let any_addend_is_invalid = calculation_items.clone().any(|e| !has_no_leading_zero(e));
    let calculation_result_is_invalid = !has_no_leading_zero(calculation_result_converted.as_str());

    if any_addend_is_invalid || calculation_result_is_invalid {
        return false;
    }

    let calculation_items = calculation_items.map(|s| s.parse::<u64>().unwrap());

    let calculation_converted_calculated = calculation_items.fold(0, |acc, value| acc + value);
    if calculation_converted_calculated.to_string() == calculation_result_converted {
        println!(
            "{calculation} == {calculation_result} -> {calculation_converted} == {calculation_result_converted} -> {calculation_converted_calculated} -> {}",
            calculation_converted_calculated.to_string() == calculation_result_converted
        );
    }
    return calculation_converted_calculated.to_string() == calculation_result_converted;
}

pub fn solve(input: &str) -> Option<HashMap<char, u8>> {
    let mut result = HashMap::new();
    let (calculation, calculation_result) = input.split_once(" == ")?;
    // let words: Vec<&str> = calculation.split(" + ").collect();
    let letters = input
        .replace(&[' ', '+', '='], "")
        .chars()
        .fold(vec![], |mut acc, value| {
            if !acc.contains(&value) {
                acc.push(value);
            }
            acc
        });

    /* println!(
        "input: {input}; calculation: {calculation}; calcutation_result: {calculation_result}; words: {:?}, result: {:?}",
        words, result,
    ); */

    let result =
        try_each_value_of_result_for_letters(&mut result, calculation, calculation_result, letters);

    println!("Found {:?}", result);

    return result;
}

fn try_each_value_of_result_for_letters(
    result: &mut HashMap<char, u8>,
    calculation: &str,
    calculation_result: &str,
    remaining_letters_to_test: Vec<char>,
) -> Option<HashMap<char, u8>> {
    let letter_to_test = Some(*remaining_letters_to_test.first().unwrap());
    for i in 0..10 as u8 {
        if result.values().any(|&e| e == i) {
            println!(
                "skipping {:?} = {i} because it's already in the result",
                letter_to_test
            );
            continue;
        }
        result.insert(letter_to_test.unwrap(), i);
        println!("testing {:?} with {:?} = {i}", result, letter_to_test);

        let remaining_letters_to_test: Vec<char> = remaining_letters_to_test
            .iter()
            .filter(|&&e| e != letter_to_test.unwrap())
            .map(|&e| e)
            .collect();
        if remaining_letters_to_test.is_empty() {
            let try_calculation = try_calculation(calculation, calculation_result, result.clone());
            if try_calculation {
                println!("{calculation} = {calculation_result} -> {try_calculation}");
                return Some(result.clone());
            }
        } else {
            let res = try_each_value_of_result_for_letters(
                result,
                calculation,
                calculation_result,
                remaining_letters_to_test,
            );
            if res.is_some() {
                return res;
            }
        }
    }
    result.remove(&letter_to_test.unwrap());
    None
}
