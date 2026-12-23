pub struct Token {
    pub text: String,
    pub start: usize,
    pub end: usize
}


fn is_separator(c: char) -> bool {
    c.is_whitespace() || c.is_ascii_punctuation() || c == '।' || c == '॥'
}

pub fn tokenize(text: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut start: Option<usize> = None;

    for (i, c) in text.char_indices() {
        if is_separator(c) {
            if let Some(s) = start {
                tokens.push(Token {
                    text: text[s..i].to_lowercase(),
                    start: s,
                    end: i
                });
                start = None;
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }

    if let Some(s) = start {
        tokens.push(Token {
            text: text[s..].to_lowercase(),
            start: s,
            end: text.len()
        });
    }

    tokens // Return the vector of tokens
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_english_on_spaces_and_punctuation() {
        let tokens = tokenize("Hello, world");
        let words: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(words, vec!["hello", "world"]);
    }

    #[test]
    fn splits_bangla_on_dari() {
        let words: Vec<String> = tokenize("আমি ভাত খাই| তুমি?") // Ami Vat Khai| Tumi?
            .into_iter()
            .map(|t| t.text)
            .collect();
            assert_eq!(words, vec!["আমি", "ভাত", "খাই", "তুমি"]);
    }

    
    #[test]
    fn byte_offsets_point_back_into_original_string() {
            let text = "আমি ভাত";
            let tokens = tokenize(text);
            assert_eq!(&text[tokens[1].start..tokens[1].end], "ভাত");
        }

    #[test]
    fn empty_and_separator_only_input_gives_no_tokens() {
        assert!(tokenize("").is_empty());
        assert!(tokenize("  ।, ").is_empty());
    }

    #[test]
    fn look_at_bytes() {
        let s = "আমি।";
        println!("chars: {}", s.chars().count());
        println!("bytes: {}", s.len());
        for b in s.bytes() {
            println!("{}", b);
        }
        }
    }