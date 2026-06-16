mod operador_option;
mod operador_result;
mod io_error;
mod erro_customizado;
mod erro_customizado_trait_debug;

fn main() {
    operador_option::operador_option();
    operador_result::operador_result();
    io_error::io_error();
    erro_customizado::erro_customizado();
    erro_customizado_trait_debug::erro_customizado_trait_debug();
}