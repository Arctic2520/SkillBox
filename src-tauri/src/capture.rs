//! Windows Graphics Capture bound to a verified, private Engine player.
//! No desktop or monitor capture paths. No frames are saved to disk.
use super::*;
use std::ptr::null_mut;
use windows::{
    core::{factory, Interface, GUID},
    Graphics::{
        Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession},
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Foundation::{HGLOBAL, HMODULE, HWND},
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE, Direct3D11::*, Dxgi::IDXGIDevice, GdiPlus as gd,
        },
        System::{
            Com::{StructuredStorage::CreateStreamOnHGlobal, STREAM_SEEK_END, STREAM_SEEK_SET},
            WinRT::{
                Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
                Graphics::Capture::IGraphicsCaptureItemInterop,
                RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED,
            },
        },
    },
};
pub struct Runtime(usize);
impl Runtime {
    pub fn new() -> Result<Self> {
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED)?;
            let mut token = 0;
            let init = gd::GdiplusStartupInput {
                GdiplusVersion: 1,
                SuppressExternalCodecs: true.into(),
                ..Default::default()
            };
            if gd::GdiplusStartup(&mut token, &init, null_mut()) != gd::Ok {
                RoUninitialize();
                bail!("无法启动画面编码");
            }
            Ok(Self(token))
        }
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe {
            gd::GdiplusShutdown(self.0);
            RoUninitialize();
        }
    }
}
unsafe fn jpeg(map: &D3D11_MAPPED_SUBRESOURCE, w: u32, h: u32) -> Result<Vec<u8>> {
    // GDI+ PixelFormat32bppRGB ignores alpha in the mapped BGRA surface.
    let stream = CreateStreamOnHGlobal(HGLOBAL::default(), true)?;
    let mut bitmap = null_mut();
    ensure!(
        gd::GdipCreateBitmapFromScan0(
            w as i32,
            h as i32,
            map.RowPitch as i32,
            0x22009,
            Some(map.pData.cast()),
            &mut bitmap
        ) == gd::Ok,
        "无法读取图像"
    );
    let id = GUID::from_u128(0x557cf401_1a04_11d3_9a73_0000f81ef32e);
    let status = gd::GdipSaveImageToStream(bitmap.cast(), &stream, &id, std::ptr::null());
    gd::GdipDisposeImage(bitmap.cast());
    ensure!(status == gd::Ok, "场景编码失败");
    let mut size = 0;
    stream.Seek(0, STREAM_SEEK_END, Some(&mut size))?;
    ensure!((1..=4_194_304).contains(&size), "帧长度异常");
    stream.Seek(0, STREAM_SEEK_SET, None)?;
    let mut bytes = vec![0u8; size as usize];
    let mut read = 0;
    stream
        .Read(bytes.as_mut_ptr().cast(), size as u32, Some(&mut read))
        .ok()?;
    ensure!(read as u64 == size, "场景帧不完整");
    Ok(bytes)
}
pub struct Stream<'r> {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
    device: ID3D11Device,
    ctx: ID3D11DeviceContext,
    buffer: Option<ID3D11Texture2D>,
    player: engine::Player,
    target: isize,
    _runtime: &'r Runtime,
}
impl Drop for Stream<'_> {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
impl<'r> Stream<'r> {
    pub fn open(runtime: &'r Runtime, key: &str, alive: impl Fn() -> bool) -> Result<Self> {
        ensure!(
            GraphicsCaptureSession::IsSupported()?,
            "此系统不支持独立窗口采集"
        );
        let mut player = engine::Player::launch(key)?;
        while !player.locate() {
            ensure!(
                alive() && player.started.elapsed() < Duration::from_secs(18),
                "等待专用播放窗口超时"
            );
            std::thread::sleep(Duration::from_millis(100))
        }
        let target = player.hwnd;
        let interop: IGraphicsCaptureItemInterop = factory::<GraphicsCaptureItem, _>()?;
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(HWND(target as _))? };
        ensure!(player.locate() && target == player.hwnd, "专用窗口已更改");
        let mut device = None;
        let mut ctx = None;
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )?;
        }
        let device = device.context("无法创建硬件设备")?;
        let dxgi: IDXGIDevice = device.cast()?;
        let winrt: IDirect3DDevice =
            unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()? };
        let size = item.Size()?;
        ensure!(
            size.Width > 0 && size.Height > 0 && size.Width <= 2048 && size.Height <= 1280,
            "场景尺寸异常"
        );
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let session = pool.CreateCaptureSession(&item)?;
        let _ = session.SetIsCursorCaptureEnabled(false);
        session.StartCapture()?;
        Ok(Self {
            session,
            pool,
            device,
            ctx: ctx.context("无法访问图形设备")?,
            buffer: None,
            player,
            target,
            _runtime: runtime,
        })
    }
    pub fn next(&mut self) -> Result<Option<Vec<u8>>> {
        ensure!(
            self.player.locate() && self.player.hwnd == self.target,
            "引擎已关闭"
        );
        let frame = match self.pool.TryGetNextFrame() {
            Ok(frame) => frame,
            Err(e) if e.code().0 == 0 => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        unsafe {
            let tex: ID3D11Texture2D = access.GetInterface()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut desc);
            if self.buffer.is_none() {
                desc.Usage = D3D11_USAGE_STAGING;
                desc.BindFlags = 0;
                desc.MiscFlags = 0;
                desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                self.device
                    .CreateTexture2D(&desc, None, Some(&mut self.buffer))?;
            }
            let buf = self.buffer.as_ref().context("缺少图像缓冲区")?;
            let mut d = D3D11_TEXTURE2D_DESC::default();
            buf.GetDesc(&mut d);
            ensure!(
                d.Width == desc.Width && d.Height == desc.Height,
                "播放窗口大小已变化"
            );
            self.ctx.CopyResource(buf, &tex);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.ctx.Map(buf, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            let result = jpeg(&mapped, d.Width, d.Height);
            self.ctx.Unmap(buf, 0);
            frame.Close()?;
            result.map(Some)
        }
    }
}
#[test]
#[ignore = "requires Wallpaper Engine and the stock Deep Space scene"]
fn live_frames() -> Result<()> {
    let lib = engine::catalog(true)?;
    let row = lib["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["group"] == "内置" && r["label"] == "Deep Space")
        .context("no test scene")?;
    let runtime = Runtime::new()?;
    let mut cap = Stream::open(&runtime, text(&row["key"]), || true)?;
    let mut frames = std::collections::HashSet::new();
    let mut largest = 0;
    for _ in 0..65 {
        std::thread::sleep(Duration::from_millis(115));
        if let Some(jpg) = cap.next()? {
            ensure!(jpg.starts_with(&[255, 216]), "invalid JPEG");
            frames.insert(hash(&jpg));
            largest = largest.max(jpg.len());
            if frames.len() >= 6 {
                break;
            }
        }
    }
    println!("Unique JPEG frames: {}, largest: {}", frames.len(), largest);
    ensure!(frames.len() >= 3 && largest > 16000, "no animated content");
    Ok(())
}
