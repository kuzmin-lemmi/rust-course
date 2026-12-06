fn main() {
    let ch1 = '7';
    let ch2 = 'Ж';
    let ch3 = '🦀';

    println!(
        "{ch1} | цифра: {} | буква: {} | UTF-8: {} | U+{:04X}",
        ch1.is_ascii_digit(),
        ch1.is_alphabetic(),
        ch1.len_utf8(),
        ch1 as u32
    );
    println!(
        "{ch2} | цифра: {} | буква: {} | UTF-8: {} | U+{:04X}",
        ch2.is_ascii_digit(),
        ch2.is_alphabetic(),
        ch2.len_utf8(),
        ch2 as u32
    );
    println!(
        "{ch3} | цифра: {} | буква: {} | UTF-8: {} | U+{:04X}",
        ch3.is_ascii_digit(),
        ch3.is_alphabetic(),
        ch3.len_utf8(),
        ch3 as u32
    );
}
