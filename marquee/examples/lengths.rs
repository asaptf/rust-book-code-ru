//! Длина строки в байтах и в символах (`char`) для разных алфавитов.
//! `Ame\u{301}lie` — то же «Amélie», но буква é записана двумя символами:
//! «e» и отдельный знак ударения.

use marquee::shorten;

fn main() {
    for s in ["Heat", "Брат", "Amélie", "Ame\u{301}lie", "🎬"] {
        println!("{s:<8} байт: {:>2}  символов: {}", s.len(), s.chars().count());
    }

    let title = "Брат";
    println!("get(..2) = {:?}", title.get(..2));
    println!("get(..3) = {:?}", title.get(..3));

    // Режем по символам, но ударение — отдельный символ, и оно теряется.
    println!("{}", shorten("Ame\u{301}lie", 4));
}
