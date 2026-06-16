pub fn operador_option() {
    let numero: i32 = 6;

    match encontrar_divisor(numero) {
        Some(divisor) => {
            println!("Divisor encontrado: {}", divisor);
        }
        None => {
            println!("Nenhum divisor encontrado para o número {}.", numero);
        }
    }
}

fn encontrar_divisor(numero: i32) -> Option<i32> {
    if numero % 2 == 0 {
        Some(2)
    } else if numero % 3 == 0 {
        Some(3)
    } else {
        None
    }
}