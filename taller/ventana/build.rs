fn main() {
    let c = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/taller.slint", c).expect("la ventana no se pudo compilar");
}
