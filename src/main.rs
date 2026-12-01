#[derive(Debug)]
struct Event {
    year: u32,
    description: String,
}

fn main() {
    let events = vec![
        Event {
            year: 2015,
            description: "Вышла стабильная версия Rust 1.0 🦀".to_string(),
        },
        Event {
            year: 2024,
            description: "Я стал разработчиком на Rust! 💪".to_string(),
        },
    ];

    for event in &events {
        println!("{}: {}", event.year, event.description);
    }
    println!("Всего событий: {}", events.len());
}
