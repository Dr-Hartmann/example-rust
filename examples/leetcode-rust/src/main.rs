mod problems;
use problems::*;

fn main() -> anyhow::Result<()> {
    println!("It`s work, isn`t?");
    print!("Здесь нет ");

    loop {
        let Some(num) = choose_task() else {
            break;
        };

        println!("Выбрано: {}", num);
        match num {
            1 => {
                let start = std::time::Instant::now();
                let _ = two_sum_hash_table((1..=10_000).collect(), 19_999);
                eprintln!("hash_table = {:#?}", start.elapsed());

                let start = std::time::Instant::now();
                let _ = two_sum_brute_force((1..=10_000).collect(), 19_999);
                eprintln!("hash_table = {:#?}", start.elapsed());
            }
            2 => {
                let (l1, l2) = (17, 129);
                let res = &l1 + &l2;
                let out = add_two_numbers(17, 129);
                println!("{l1} + {l2} = {res}");
                println!("Answer: {:?}", out);
                println!("Answer: {}", list_to_i32(Some(out)));
            }
            3 => {
                let len = length_of_longest_substring("abcdabcdebbacfgjku");
                println!("{len}");
            }
            9 => {
                let x = 122;
                let out = if is_palindrome_math(x) && is_palindrome_string(x) {
                    "является палиндромом"
                } else {
                    "не является палиндромом"
                };
                println!("{x} {}", out);
            }
            13 => {
                let cases = ["III", "IV", "IX", "LVIII", "MCMXCIV", "Z"];

                for c in cases {
                    match roman_to_int(c) {
                        Ok(v) => println!("{c}\t->\t{v}"),
                        Err(e) => println!("{e}"),
                    };
                }
            }
            3898 => {
                let cases = vec![
                    vec![vec![0, 1, 1], vec![1, 0, 1], vec![1, 1, 0]],
                    vec![vec![0, 1, 0], vec![1, 0, 0], vec![0, 0, 0]],
                    vec![vec![0]],
                ];
                for matrix in cases {
                    let res = find_degrees(matrix.clone());
                    println!("{matrix:?}\t->\t{res:?}");
                }
            }
            n => unreachable!("непонятно: {n}"),
        }
    }

    Ok(())
}

use inquire::Select;

#[derive(Clone)]
struct Task {
    id: u16,
    name: &'static str,
}

fn choose_task() -> Option<u16> {
    let tasks = vec![
        Task {
            id: 1,
            name: "Two Sum",
        },
        Task {
            id: 2,
            name: "Add Two Numbers",
        },
        Task {
            id: 3,
            name: "Longest Substring",
        },
        Task {
            id: 9,
            name: "Palindrome Number",
        },
        Task {
            id: 13,
            name: "Roman to Integer",
        },
        Task {
            id: 3898,
            name: "Find the Degree of Each Vertex",
        },
    ];

    let selected = Select::new("Выберите задание", tasks).prompt().ok()?;
    Some(selected.id)
}

impl std::fmt::Display for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} — {}", self.id, self.name)
    }
}
