//! Три способа собрать строку: `push_str`, `+` и `format!`.

fn main() {
    let mut line = String::from("Сталкер");
    line.push_str(", ");
    line.push('2');
    line.push_str(" зал");
    println!("{line}");

    let title = String::from("Брат");
    let time = String::from("21:00");
    // `+` забирает левую строку во владение и дописывает к ней правую по ссылке.
    let show = title + " " + &time;
    println!("{show}");
    // println!("{title}"); // E0382: title перемещена в show

    let hall = 2;
    let show = format!("{show}, зал {hall}");
    println!("{show}");
}
