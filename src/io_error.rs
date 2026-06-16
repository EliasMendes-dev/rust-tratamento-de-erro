use std::fs::File;
use std::io::{self, Read};

pub fn io_error() {
    match ler_arquivo("arquivo.txt") {
        Ok(conteudo) => println!("Conteúdo do arquivo:\n{}", conteudo),
        Err(erro) => println!("Erro ao ler arquivo: {}", erro),
    }
}

fn ler_arquivo(nome: &str) -> Result<String, io::Error> {
    let mut arquivo = File::open(nome)?;
    let mut conteudo = String::new();
    arquivo.read_to_string(&mut conteudo)?;
    Ok(conteudo)
}