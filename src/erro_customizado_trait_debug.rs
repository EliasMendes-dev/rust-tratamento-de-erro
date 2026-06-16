use std::error::Error;
use std::fs::File;
use std::io::{self, Read};

#[derive(Debug)]
enum ErroDeTransacao {
    SaldoInsuficiente { saldo_atual: f64, tentativa_saque: f64 },
    ErroDeAutenticacao,
    ErroDeRede,
    ErroComFonte { mensagem: String, fonte: Box<dyn Error> },
}

impl std::fmt::Display for ErroDeTransacao {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ErroDeTransacao::SaldoInsuficiente {
                saldo_atual,
                tentativa_saque,
            } => {
                write!(
                    f,
                    "Saldo insuficiente: saldo atual R${}, tentativa de saque R${}",
                    saldo_atual,
                    tentativa_saque
                )
            }
            ErroDeTransacao::ErroDeAutenticacao => {
                write!(f, "Erro de autenticação: usuário não pode ser autenticado")
            }
            ErroDeTransacao::ErroDeRede => {
                write!(f, "Erro de rede: não foi possível conectar ao servidor")
            }
            ErroDeTransacao::ErroComFonte { mensagem, fonte } => {
                write!(f, "{}: {}", mensagem, fonte)
            }
        }
    }
}

impl std::error::Error for ErroDeTransacao {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ErroDeTransacao::ErroComFonte { fonte, .. } => Some(fonte.as_ref()),
            _ => None,
        }
    }
}

fn ler_conteudo_arquivo(nome_arquivo: &str) -> Result<String, io::Error> {
    let mut arquivo = File::open(nome_arquivo)?;
    let mut conteudo = String::new();
    arquivo.read_to_string(&mut conteudo)?;
    Ok(conteudo)
}

fn processar_transacao(
    valor: f64,
    autenticado: bool,
    falha_na_rede: bool,
    com_fonte: bool,
) -> Result<(), ErroDeTransacao> {
    let saldo = 100.0;

    if valor > saldo {
        return Err(ErroDeTransacao::SaldoInsuficiente {
            saldo_atual: saldo,
            tentativa_saque: valor,
        });
    }

    if !autenticado {
        return Err(ErroDeTransacao::ErroDeAutenticacao);
    }

    if falha_na_rede {
        return Err(ErroDeTransacao::ErroDeRede);
    }

    if com_fonte {
        let resultado_arquivo: Result<String, io::Error> = ler_conteudo_arquivo("arquivo.txt");

        match resultado_arquivo {
            Ok(_) => {}
            Err(erro) => {
                return Err(ErroDeTransacao::ErroComFonte {
                    mensagem: "Erro ao abrir arquivo".to_string(),
                    fonte: Box::new(erro),
                });
            }
        }
    }

    Ok(())
}

pub fn erro_customizado_trait_debug() {
    match processar_transacao(10.0, true, false, true) {
        Ok(_) => println!("Transação processada com sucesso"),
        Err(e) => {
            println!("Falha ao processar transação: {}", e);

            if let Some(source) = e.source() {
                println!("Causado por: {}", source);
            }
        }
    }
}