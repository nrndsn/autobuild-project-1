use clap::{App, Arg};
use wgpu::Adapter;

fn main() {
    let matches = App::new("GPU Info")
        .version("1.0")
        .author("Your Name <your.email@example.com>")
        .about("Displays information about the GPU running on your system.")
        .get_matches();

    if matches.is_present("list") {
        list_gpu_info();
    } else {
        println!("Usage: gpu-info --list");
    }
}

fn list_gpu_info() {
    let instance = wgpu::Instance::new(wgpu::Backends::all());
    let adapters = instance.request_adapters(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    });

    for adapter in adapters {
        if let Some(adapter) = adapter {
            println!("GPU Name: {}", adapter.get_info().name);
            println!("Driver Version: {:?}", adapter.get_info().driver_version);
            println!("Adapter Type: {:?}", adapter.get_info().adapter_type);
        }
    }
}