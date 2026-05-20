use std::io;
use std::{thread, time};

fn main() {
    let delay_1 = time::Duration::from_secs(1);
    let delay_2 = time::Duration::from_secs(2);

    println!("Привет! Это программа для решения квадратных уравнений."); 
    println!("Пожалуйста, введите все данные корректно. Общий вид уравнения: ax^2 + bx + c = 0.");
    println!("Поэтому, если в вашем уравнении есть знак -, то пишите - с ее значением.");
    println!("Например, в уравнении -x^2 - 2x + 15 = 0, a = -1, b = -2, c = 15");
    
    loop {
        println!("Нажмите любую кнопку чтобы продолжить..");
        let mut continue_btn = String::new();
        match io::stdin().read_line(&mut continue_btn) {
            Ok(_) => {
                // Создание пустых переменных,
                // а также получение и присвоение данных с ввода юзера(конечно же после перевода их в числа и с обработкой ошибок) 
                let value_a_num: f64;
                let value_b_num: f64;
                let value_c_num: f64;

                // Для а
                value_a_num = loop {
                    thread::sleep(delay_1);
                    println!("Введите данные для a: ");
                    let mut value_a = String::new();
                    match io::stdin().read_line(&mut value_a) {
                        Ok(_) => {
                            match value_a.trim().parse::<f64>() {
                                Ok(num) => {
                                    println!("Данные для a приняты!");
                                    break num;
                                },
                                Err(e) => {
                                    println!("Скорее всего вы ввели не число. Ошибка: {}.", e);
                                }
                            }
                        },
                        Err(e) => {
                            println!("Ошибка ввода данных для а: {}.", e)
                        }
                    }
                };
                // Для b
                value_b_num = loop {
                    println!("");
                    println!("Введите данные для b: ");
                    let mut value_b = String::new();
                    match io::stdin().read_line(&mut value_b) {
                        Ok(_) => {
                            match value_b.trim().parse::<f64>() {
                                Ok(num) => {
                                    println!("Данные для b приняты!");
                                    break num;
                                },
                                Err(e) => {
                                    println!("Скорее всего вы ввели не число. Ошибка: {}.", e);
                                }
                            }
                        },
                        Err(e) => {
                            println!("Ошибка ввода данных для b: {}.", e)
                        }
                    }
                };
                // Для с
                value_c_num = loop {
                    println!("");
                    println!("Введите данные для c: ");
                    let mut value_c = String::new();
                    match io::stdin().read_line(&mut value_c) {
                        Ok(_) => {
                            match value_c.trim().parse::<f64>() {
                                Ok(num) => {
                                    println!("Данные для c приняты!");
                                    break num;
                                },
                                Err(e) => {
                                    println!("Скорее всего вы ввели не число. Ошибка: {}.", e);
                                }
                            }
                        },
                        Err(e) => {
                            println!("Ошибка ввода данных для c: {}.", e)
                        }
                    }
                };
                
                
                // Происходят махинации с внешним видом переменных для красивого вывода уравнения в консоль.
                let mut view_a: String = String::new();
                view_a = if value_a_num >= 0.0 {
                    format!("{}", value_a_num).to_string()
                } else {
                    format!("-{}", -value_a_num).to_string()
                };
                let mut view_b: String = String::new();
                view_b = if value_b_num >= 0.0 {
                    format!("+ {}", value_b_num).to_string()
                } else {
                    format!("- {}", -value_b_num).to_string()
                };
                let mut view_c: String = String::new();
                view_c = if value_c_num >= 0.0 {
                    format!("+ {}", value_c_num).to_string()
                } else {
                    format!("- {}", -value_c_num).to_string()
                };
                    
                // Сам вывод уравнения в консоль
                thread::sleep(delay_1);
                println!("Ваше уравнение: {}x^2 {}x {} = 0", view_a, view_b, view_c);
                thread::sleep(delay_1);
                println!("Идет вычисление....");
                thread::sleep(delay_1);
                println!("------------------------------------------------------------");
                
                // Вычисления и нахождение корней для уравнения
                let discriminant: f64 = (value_b_num * value_b_num) - (4.0  * value_a_num * value_c_num);
                if discriminant > 0.0 {
                    let final_discriminant: f64 = discriminant.sqrt();
                    let x_1 = (-value_b_num - final_discriminant) / (2.0 * value_a_num);
                    let x_2 = (-value_b_num + final_discriminant) / (2.0 * value_a_num);

                    println!("Результат: У уравнения 2 корня => х_1 = {}, х_2 = {}", x_1, x_2);
                } else if discriminant == 0.0 {
                    let x: f64 = -value_b_num / (2.0 * value_a_num);
                    println!("Результат: У уравнения 1 корень => х = {}", x);

                } else if discriminant < 0.0 {
                    println!("Результат: У уравнения нету действительных корней.");
                } else {
                    println!("Извините, произошла непредвиденная ошибка");
                }
                println!("");
            },
            Err(e) => {
                println!("Ошибочка: {}", e)
            }
            // Конец программы по вычислению корней.
        }
    }
}
