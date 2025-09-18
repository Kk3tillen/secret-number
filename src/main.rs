use std::io;
use rand::Rng;

fn main() -> io::Result<()> {
    let numero_secreto = rand::rng().random_range(1..=100);

    loop {
        let mut string = String::new();
        println!("Digite um número: ");
        io::stdin().read_line(&mut string)?;

        let value = match string.trim().parse::<i32>() {
            Ok(num) => num,
            Err(_) => {
                println!("Por favor, digite um número válido.");
                continue;
            }
        };

        if value == numero_secreto {
            println!("Parabéns! Você acertou o número secreto.");
            break;
        } else if value < numero_secreto {
            println!("O número secreto é maior. Tente novamente.");
        } else {
            println!("O número secreto é menor. Tente novamente.");
        }
    }

    Ok(())
}