use std::env;
use std::fs;
use std::process;

pub fn last_chars(line: &str) -> String {
    let mut chars: Vec<char> = line.chars().rev().take(3).collect();
    chars.reverse();
    chars.into_iter().collect()
}

pub fn process_text(text: &str) -> String {
    let mut output = String::new();
    for line in text.lines() {
        output.push_str(&last_chars(line));
        output.push('\n');
    }
    output
}

fn usage(program: &str) {
    eprintln!("Usage: {program} <file>");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        usage(args.first().map(String::as_str).unwrap_or("lastchars-rs"));
        process::exit(2);
    }

    let text = match fs::read_to_string(&args[1]) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("error: could not read '{}': {error}", args[1]);
            process::exit(1);
        }
    };

    print!("{}", process_text(&text));
}

#[cfg(test)]
mod tests {
    use super::{last_chars, process_text};

    #[test]
    fn returns_last_three_characters() {
        assert_eq!(last_chars("alphabet"), "bet");
    }

    #[test]
    fn keeps_exactly_three_characters() {
        assert_eq!(last_chars("abc"), "abc");
    }

    #[test]
    fn returns_short_lines_unchanged() {
        assert_eq!(last_chars("ab"), "ab");
    }

    #[test]
    fn handles_a_single_character() {
        assert_eq!(last_chars("x"), "x");
    }

    #[test]
    fn blank_lines_stay_blank() {
        assert_eq!(process_text("one\n\ntwo"), "one\n\ntwo\n");
    }

    #[test]
    fn leading_spaces_count_toward_three_characters() {
        assert_eq!(last_chars("  beta"), "eta");
        assert_eq!(last_chars("  ab"), " ab");
    }

    #[test]
    fn empty_input_produces_empty_output() {
        assert_eq!(process_text(""), "");
    }

    #[test]
    fn final_line_without_newline_is_processed() {
        assert_eq!(process_text("final"), "nal\n");
    }

    #[test]
    fn trailing_newline_does_not_add_an_extra_blank_line() {
        assert_eq!(process_text("one\n"), "one\n");
    }

    #[test]
    fn unicode_scalar_values_are_counted() {
        assert_eq!(last_chars("aé界🙂"), "é界🙂");
        assert_eq!(last_chars("🙂🚀a"), "🙂🚀a");
    }
}
