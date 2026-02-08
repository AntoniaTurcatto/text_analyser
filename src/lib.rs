mod analyser;

pub use analyser::TextStats;
pub use analyser::TopWords;

pub fn analyse(txt: &str, top_used_words: TopWords) -> TextStats{
    analyser::analyse_txt(txt, top_used_words)
}