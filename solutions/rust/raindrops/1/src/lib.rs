pub fn raindrops(n: u32) -> String {

    let divSeven = n % 7;
    let divFive = n % 5;
    let divThree = n % 3;

    let mut result = String::new();

    if divThree == 0 {
        result.push_str("Pling");
    }

    if divFive == 0 {
        result.push_str("Plang");
    }

    if divSeven == 0 {
        result.push_str("Plong");
    }

    if result.is_empty() {
        return n.to_string();
    }

    result
    
}
