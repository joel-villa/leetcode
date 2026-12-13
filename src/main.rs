pub fn replace_digits(s: String) -> String {
    // Problem 1844: https://leetcode.com/problems/replace-all-digits-with-characters/?envType=daily-question&envId=2026-12-13

    let mut s_new = String::new();
    let mut chars = s.chars();
    let mut non_digit = chars.next();
    while non_digit.is_some() {
        let fst_char = non_digit.unwrap();
        s_new.push(fst_char);
        match chars.next() {
            Some(digit_char) => {
                let increment = digit_char.to_digit(10).unwrap() as u16;
                let mut dst: [u16; 1] = [0];
                let snd_char =
                    char::from_u32((fst_char.encode_utf16(&mut dst)[0] + increment) as u32)
                        .unwrap();
                s_new.push(snd_char);
            }
            None => print!("Error in replace_digits()"),
        }
        non_digit = chars.next();
    }
    return s_new;
}

fn main() {
    println!("Hello, world!");
    println!("{}", replace_digits(String::from("a1c1e1")));
}
