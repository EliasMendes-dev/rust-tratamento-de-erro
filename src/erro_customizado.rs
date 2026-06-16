use regex::Regex;
use std::error::Error;
use std::fmt;

#[derive(Debug)]
enum ValidationError {
    EmptyName(String),
    NonUniqueName(String),
    InvalidFormat(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl Error for ValidationError {}

fn validar_nome(nome: &str, nomes_existentes: &[&str]) -> Result<(), Box<dyn Error>> {
    if nome.is_empty() {
        return Err(Box::new(ValidationError::EmptyName(
            "O nome não pode ser vazio".to_string(),
        )));
    } else if nomes_existentes.contains(&nome) {
        return Err(Box::new(ValidationError::NonUniqueName(
            "O nome deve ser unico".to_string(),
        )));
    }

    let regex = Regex::new(r"^[a-zA-Z\s]+$").unwrap();

    if !regex.is_match(nome) {
        return Err(Box::new(ValidationError::InvalidFormat(
            "O nome não está no padrão permitido".to_string(),
        )));
    }

    Ok(())
}

pub fn erro_customizado() {
    let nomes_existentes = vec!["Alice", "Bob"];
    let testes = vec!["Bob", "", "123 Danilo", "Danilo", "Alice"];

    for nome in testes {
        match validar_nome(nome, &nomes_existentes) {
            Ok(_) => println!("✔ Nome válido: {}", nome),
            Err(e) => {
                println!("❌ Erro de validação: {}", e);

                match e.downcast_ref::<ValidationError>().unwrap() {
                    ValidationError::EmptyName(erro) => {
                        println!(
                            "Erro de validação: o nome não pode ser vazio - {}",
                            erro
                        )
                    }
                    ValidationError::NonUniqueName(erro) => {
                        println!("{}", erro);
                        println!("Erro de validação: o nome não é único");
                        println!("Por favor, escolha um nome diferente.");
                    }
                    ValidationError::InvalidFormat(erro) => {
                        println!(
                            "Erro de validação: o formato do nome é inválido - {}",
                            erro
                        )
                    }
                }
            }
        }
    }
}