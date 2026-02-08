use std::collections::HashMap;

pub enum TopWords{
    Nil,
    Val(usize),
}

#[derive(Debug)]
#[derive(PartialEq)]
pub struct TextStats {
    pub lines: usize,
    pub top_used_words: Vec<(String, usize)>,
}

pub fn analyse_txt(txt: &str, top_used_words: TopWords) -> TextStats{
    let lines = txt.lines().count();
    let tokens= txt.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty());

    let top_used_words = frequency(tokens, top_used_words);
    TextStats { lines, top_used_words }
}

fn frequency<'a, I>(tokens: I, top_w: TopWords) -> Vec<(String, usize)>
where
    I: Iterator<Item = &'a str>,
{
    let mut freq = HashMap::new();

    for token in tokens {
        *freq.entry(token).or_insert(0) += 1;
    }

    let mut items: Vec<_> = freq
        .into_iter()
        .map(|(word, count)| (word.to_string(), count))
        .collect();

    if let TopWords::Val(top_w) = top_w {
        items.sort_by(|a, b| b.1.cmp(&a.1));
        items.truncate(top_w);
    }
    items
}

#[cfg(test)]
mod test{
    use super::*;

    #[test]
    fn analyse_txt_test(){
        let expected = 
            TextStats{
                lines: 5, 
                top_used_words: vec![
                    (String::from("teste"), 5),
                    (String::from("oi"), 4),
                    (String::from("tchal"), 2),
                ],
            };

        let txt_test = "\
        teste, teste teste teste
        oi
        oi teste oi oi
        tchal
        tchal";

        assert_eq!(analyse_txt(txt_test, TopWords::Val(3)), expected);    
    }
    
}