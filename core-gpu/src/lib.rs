use std::{sync::Arc};

use winit::window::Window;

pub struct CreamGpu<'a> {
    pub instance: wgpu::Instance,
    pub surface: CreamGpuSurface<'a>,
    pub hardware: CreamGpuHardware,
}

pub struct CreamGpuSurface<'a> {
    pub surface: wgpu::Surface<'a>,
    pub config: wgpu::SurfaceConfiguration,
    pub format: wgpu::TextureFormat,
}

pub struct CreamGpuHardware {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::Adapter,
}

impl CreamGpuHardware {
    pub async fn new(ins: &wgpu::Instance) -> Self {
        let adapter = ins
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .unwrap();

        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: None,
            memory_hints: wgpu::MemoryHints::default(),
            experimental_features: wgpu::ExperimentalFeatures::default(),
            required_features: wgpu::Features::default(),
            required_limits: wgpu::Limits::default(),
            trace: wgpu::Trace::default(),
        }).await.unwrap();

        Self {
            adapter,
            device,
            queue
        }
    }
}

impl<'a> CreamGpuSurface<'a> {
    pub async fn new(window: Arc<winit::window::Window>, ins: &wgpu::Instance, hardware: &CreamGpuHardware) -> Self {
        let size = window.inner_size();
        let surface = ins.create_surface(window).unwrap();
        let caps = surface.get_capabilities(&hardware.adapter);
        let format = caps.formats.iter().find(|f| f.is_srgb()).copied().unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width,
            height: size.height,
            present_mode: caps.present_modes[0],
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::default(),
        };
        surface.configure(&hardware.device, &config);
        Self {
            surface, config, format
        }
    }
}

impl<'a> CreamGpu<'a> {
    pub async fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::default();
        let hardware = CreamGpuHardware::new(&instance).await;
        let surface = CreamGpuSurface::new(window, &instance, &hardware).await;
        Self {
            instance,
            hardware,
            surface: surface
        }
    }
}
