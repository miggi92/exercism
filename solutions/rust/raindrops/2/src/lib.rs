pub fn raindrops(n: u32) -> String {

    let div_seven = n % 7;
    let div_five = n % 5;
    let div_three = n % 3;

    let mut result = String::new();

    if div_three == 0 {
        result.push_str("Pling");
    }

    if div_five == 0 {
        result.push_str("Plang");
    }

    if div_seven == 0 {
        result.push_str("Plong");
    }

    if result.is_empty() {
        return n.to_string();
    }

    result
    
}
