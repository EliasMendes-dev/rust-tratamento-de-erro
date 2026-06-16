# 📚 Estudos de Tratamento de Erros em Rust

Este repositório reúne exemplos práticos de tratamento de erros em Rust, organizados em módulos pequenos para facilitar o estudo e a evolução do código.

---

# 📌 Estrutura do projeto

O ponto de entrada fica em [src/main.rs](src/main.rs) e apenas chama os módulos de demonstração:

- [src/operador_option.rs](src/operador_option.rs)
- [src/operador_result.rs](src/operador_result.rs)
- [src/io_error.rs](src/io_error.rs)
- [src/erro_customizado.rs](src/erro_customizado.rs)
- [src/erro_customizado_trait_debug.rs](src/erro_customizado_trait_debug.rs)

---

# 1️⃣ `Option`

O módulo [src/operador_option.rs](src/operador_option.rs) mostra como retornar um valor opcional quando a resposta pode existir ou não.

## Exemplo do projeto

```rust
fn encontrar_divisor(numero: i32) -> Option<i32> {
    if numero % 2 == 0 {
        Some(2)
    } else if numero % 3 == 0 {
        Some(3)
    } else {
        None
    }
}
```

## O que ele demonstra

- Retorno opcional com `Some` e `None`
- Uso de `match` para tratar o resultado
- Cenário simples de busca por divisor

---

# 2️⃣ `Result`

O módulo [src/operador_result.rs](src/operador_result.rs) mostra uma operação que pode falhar ao calcular a raiz quadrada de um número negativo.

## Exemplo do projeto

```rust
fn calcular_raiz_quadrada(numero: f64) -> Result<f64, String> {
    if numero >= 0.0 {
        Ok(numero.sqrt())
    } else {
        Err(String::from("número negativo não possui raiz quadrada real"))
    }
}
```

## O que ele demonstra

- Retorno com `Ok` e `Err`
- Tratamento explícito de falhas com `match`
- Mensagem de erro simples e legível

---

# 3️⃣ Operador `?`

O módulo [src/io_error.rs](src/io_error.rs) usa `?` para propagar erros de I/O ao abrir e ler um arquivo.

## Exemplo do projeto

```rust
fn ler_arquivo(nome: &str) -> Result<String, io::Error> {
    let mut arquivo = File::open(nome)?;
    let mut conteudo = String::new();
    arquivo.read_to_string(&mut conteudo)?;
    Ok(conteudo)
}
```

## O que ele demonstra

- Leitura de arquivo com `File` e `Read`
- Propagação automática de erro com `?`
- Redução de aninhamento de `match`

---

# 4️⃣ Erro customizado

O módulo [src/erro_customizado.rs](src/erro_customizado.rs) valida nomes e retorna erros próprios para regras de negócio.

## Exemplo do projeto

```rust
#[derive(Debug)]
enum ValidationError {
    EmptyName(String),
    NonUniqueName(String),
    InvalidFormat(String),
}
```

## O que ele demonstra

- Erros específicos para cada regra violada
- Implementação de `Display` e `Error`
- Conversão para `Box<dyn Error>` quando o chamador precisa tratar erros de forma genérica

---

# 5️⃣ Erro customizado com fonte

O módulo [src/erro_customizado_trait_debug.rs](src/erro_customizado_trait_debug.rs) mostra como encapsular um erro original dentro de um erro mais rico, preservando a causa raiz.

## Exemplo do projeto

```rust
#[derive(Debug)]
enum ErroDeTransacao {
    SaldoInsuficiente { saldo_atual: f64, tentativa_saque: f64 },
    ErroDeAutenticacao,
    ErroDeRede,
    ErroComFonte { mensagem: String, fonte: Box<dyn Error> },
}
```

## O que ele demonstra

- Erro com contexto adicional
- Encadeamento de causa usando `source()`
- Tratamento de falhas com maior rastreabilidade

---

# 🎯 Como executar

```bash
cargo run
```

Ao executar, o programa imprime os resultados de cada módulo em sequência.

---

# 🎯 Objetivo

Ao concluir estes estudos, você será capaz de:

- Trabalhar com valores opcionais usando `Option`.
- Tratar falhas utilizando `Result`.
- Propagar erros com o operador `?`.
- Criar erros customizados para regras de negócio.
- Encadear erros preservando a causa original.
