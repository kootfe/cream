fn main() {
    let mut app = cream::app::App::new("Test");

    app.on_ready = Some(Box::new(|window| {
        pollster::block_on(async {
            let gpu = cream::gpu::CreamGpu::new(window).await;
            println!("gpu ready: {:?}", gpu.surface.format);
        });
    }));

    app.run().unwrap();
}
