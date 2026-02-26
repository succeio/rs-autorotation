use windows::{
    Win32::Foundation::{HWND, RECT},
    Win32::Graphics::Direct3D::*,
    Win32::Graphics::Direct3D11::*,
    Win32::Graphics::Dxgi::*,
    Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow, GetWindowRect},
    core::*,
};

use std::thread::sleep;
use std::time::Duration;

pub struct DxgiFrameCapturer {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplicator: IDXGIOutputDuplication,
    staging_texture: Option<ID3D11Texture2D>,
    last_color: [u8; 3],
}

impl DxgiFrameCapturer {
    pub fn new() -> Result<Self> {
        unsafe {
            let mut device = None;
            let mut context = None;
            let feature_levels = [D3D_FEATURE_LEVEL_11_1];
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT, // Важно для совместимости
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;

            let device = device.unwrap();
            let context = context.unwrap();

            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let adapter = factory.EnumAdapters1(0)?;
            let output = adapter.EnumOutputs(0)?;
            let output1: IDXGIOutput1 = output.cast()?;
            let duplicator = output1.DuplicateOutput(&device)?;

            Ok(Self {
                device,
                context,
                duplicator,
                staging_texture: None,
                last_color: [0, 0, 0],
            })
        }
    }

    pub fn get_pixel_from_window(&mut self, hwnd: HWND, rel_x: i32, rel_y: i32) -> Result<[u8; 3]> {
        unsafe {
            // 1. Координаты окна
            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).map_err(|_| Error::from_win32())?;

            let abs_x = rect.left + rel_x;
            let abs_y = rect.top + rel_y;

            // 2. Попытка захвата кадра
            let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut resource: Option<IDXGIResource> = None;

            // Таймаут 10мс. Если экран не обновился, вернет DXGI_ERROR_WAIT_TIMEOUT
            let capture_result =
                self.duplicator
                    .AcquireNextFrame(10, &mut frame_info, &mut resource);

            match capture_result {
                Ok(_) => {
                    let texture: ID3D11Texture2D = resource.unwrap().cast()?;

                    // Ленивая инициализация промежуточной (staging) текстуры
                    if self.staging_texture.is_none() {
                        let mut desc = D3D11_TEXTURE2D_DESC::default();
                        texture.GetDesc(&mut desc);
                        desc.Usage = D3D11_USAGE_STAGING;
                        desc.BindFlags = 0;
                        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                        desc.MiscFlags = 0;

                        let mut staging = None;
                        self.device
                            .CreateTexture2D(&desc, None, Some(&mut staging))?;
                        self.staging_texture = staging;
                    }

                    let staging = self.staging_texture.as_ref().unwrap();
                    self.context.CopyResource(staging, &texture);

                    // Освобождаем кадр в GPU сразу после копирования
                    self.duplicator.ReleaseFrame()?;

                    // Чтение данных
                    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                    self.context
                        .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;

                    let data_ptr = mapped.pData as *const u8;
                    let row_pitch = mapped.RowPitch as usize;

                    // Защита от выхода за границы (базовая)
                    if abs_x >= 0 && abs_y >= 0 {
                        let offset = (abs_y as usize * row_pitch) + (abs_x as usize * 4);
                        // DXGI обычно возвращает BGRA
                        let b = *data_ptr.add(offset);
                        let g = *data_ptr.add(offset + 1);
                        let r = *data_ptr.add(offset + 2);
                        self.last_color = [r, g, b];
                    }

                    self.context.Unmap(staging, 0);
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                    // Кадр не обновился, возвращаем последнее известное значение
                }
                Err(e) => return Err(e), // Прочие ошибки (например, потеря устройства)
            }

            Ok(self.last_color)
        }
    }
}

// fn main() -> Result<()> {
//     let mut capturer = DxgiFrameCapturer::new()?;

//     let class_name: Vec<u16> = "GxWindowClass".encode_utf16().chain(Some(0)).collect();

//     unsafe {
//         // FindWindowW возвращает Result<HWND, windows::core::Error>
//         let hwnd_result = FindWindowW(PCWSTR(class_name.as_ptr()), PCWSTR::null());

//         match hwnd_result {
//             Ok(hwnd) => {
//                 // Теперь hwnd — это чистый тип HWND, его можно передавать в метод
//                 match capturer.get_pixel_from_window(hwnd, 1183, 762) {
//                     Ok(rgb) => println!("RGB: #{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]),
//                     Err(e) => eprintln!("Capture error: {}", e),
//                 }
//             }
//             Err(_) => eprintln!("Window not found"),
//         }
//     }
//     Ok(())
// }

fn main() -> Result<()> {
    // Инициализируем захватчик один раз вне цикла
    let mut capturer = DxgiFrameCapturer::new()?;

    println!("Запуск цикла мониторинга (Ctrl+C для выхода)...");

    loop {
        unsafe {
            // Вариант А: Искать конкретное окно
            // let class_name: Vec<u16> = "CalcFrame".encode_utf16().chain(Some(0)).collect();
            // let hwnd = FindWindowW(PCWSTR(class_name.as_ptr()), PCWSTR::null()).ok();

            // Вариант Б: Брать текущее активное окно (удобнее для тестов)
            let hwnd = GetForegroundWindow();

            if !hwnd.is_invalid() {
                // Пытаемся получить цвет пикселя в позиции 100, 100 внутри окна
                match capturer.get_pixel_from_window(hwnd, 1183, 762) {
                    Ok(rgb) => {
                        println!("Цвет пикселя: #{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                    }
                    Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
                        // Это не ошибка, просто экран не обновился
                        // Можно ничего не выводить или дублировать старое значение
                    }
                    Err(e) => {
                        eprintln!("Ошибка захвата: {}. Пересоздаем дубликатор...", e);
                        // Если произошла серьезная ошибка (например, смена разрешения),
                        // здесь стоит переинициализировать capturer.
                        if let Ok(new_cap) = DxgiFrameCapturer::new() {
                            capturer = new_cap;
                        }
                    }
                }
            } else {
                println!("Активное окно не найдено");
            }
        }

        // Задержка в 1 секунду
        sleep(Duration::from_secs(1));
    }
}
