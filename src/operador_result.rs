pub fn operador_result() {
    let valor: f64 = 25.0;

    match calcular_raiz_quadrada(valor) {
        Ok(resultado) => {
            println!("Raiz quadrada de {} = {}", valor, resultado);
        }
        Err(erro) => {
            println!("Erro: {}", erro);
        }
    }
}

fn calcular_raiz_quadrada(numero: f64) -> Result<f64, String> {
    if numero >= 0.0 {
        Ok(numero.sqrt())
    } else {
        Err(String::from(
            "número negativo não possui raiz quadrada real",
        ))
    }
}