use windows::{
  Win32::Foundation::*, Win32::Graphics::Direct3D::*, Win32::Graphics::Direct3D11::*,
  Win32::Graphics::Dxgi::*, Win32::UI::Input::KeyboardAndMouse::*,
  Win32::UI::WindowsAndMessaging::*, core::*,
};

use std::{
  sync::atomic::{AtomicBool, Ordering},
  thread,
  thread::sleep,
  time::Duration,
};

use enigo::{Direction::Click, Enigo, Keyboard, Settings};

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
      let capture_result = self
        .duplicator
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
            self
              .device
              .CreateTexture2D(&desc, None, Some(&mut staging))?;
            self.staging_texture = staging;
          }

          let staging = self.staging_texture.as_ref().unwrap();
          self.context.CopyResource(staging, &texture);

          // Освобождаем кадр в GPU сразу после копирования
          self.duplicator.ReleaseFrame()?;

          // Чтение данных
          let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
          self
            .context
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

struct Coord {
  x: i32,
  y: i32,
}

struct Spell {
  name: String,
  coord: Coord,
  key: Option<enigo::Key>,
}

fn process_action(
  capturer: &mut DxgiFrameCapturer,
  enigo: &mut Enigo,
  hwnd: HWND,
) -> windows::core::Result<()> {
  const TARGET_COLOR: [u8; 3] = [255, 0, 14];

  let rot: Vec<Spell> = vec![
    Spell {
      // если горит, то церь нельзя атакова
      // поэтому будет вечно break на старте цикла
      name: "Допустимая цель".to_string(),
      coord: Coord { x: 1162, y: 762 },
      key: None,
    },
    Spell {
      name: "Прерывание заклинания".to_string(),
      coord: Coord { x: 1364, y: 762 },
      key: Some(enigo::Key::F12),
    },
    Spell {
      name: "Извержение скверны".to_string(),
      coord: Coord { x: 1430, y: 762 },
      key: Some(enigo::Key::F6),
    },
    Spell {
      name: "Клинок скверны".to_string(),
      coord: Coord { x: 1406, y: 762 },
      key: Some(enigo::Key::F5),
    },
    Spell {
      name: "Бросок боевого клинка".to_string(),
      coord: Coord { x: 1386, y: 762 },
      key: Some(enigo::Key::F1),
    },
    Spell {
      name: "Кольцо хаоса".to_string(),
      coord: Coord { x: 1340, y: 762 },
      key: Some(enigo::Key::F3),
    },
    Spell {
      name: "Пронзающий взгляд".to_string(),
      coord: Coord { x: 1227, y: 762 },
      key: Some(enigo::Key::F8),
    },
    Spell {
      name: "Танец клинков".to_string(),
      coord: Coord { x: 1251, y: 762 },
      key: Some(enigo::Key::F9),
    },
    Spell {
      name: "Удар хаоса".to_string(),
      coord: Coord { x: 1204, y: 762 },
      key: Some(enigo::Key::F10),
    },
    Spell {
      name: "Артефакт".to_string(),
      coord: Coord { x: 1295, y: 762 },
      key: Some(enigo::Key::F11),
    },
  ];

  // Проходим по вектору
  for spell in rot {
    match capturer.get_pixel_from_window(hwnd, spell.coord.x, spell.coord.y) {
      Ok(rgb) => {
        // Сравниваем полученный цвет с эталоном заклинания
        if rgb == TARGET_COLOR {
          println!(
            "Сработало: {}! Цвет совпал. Нажимаем {:?}",
            spell.name, spell.key
          );

          // Нажимаем клавишу
          match spell.key {
            Some(k) => {
              let _ = enigo.key(k, Click);
            }
            None => {}
          }
          break;
        }
      }
      Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {
        // Если таймаут, просто идем к следующему кадру/заклинанию
        continue;
      }
      Err(e) => {
        // Если ошибка захвата критическая (например, потеря устройства)
        // пробрасываем её наверх для пересоздания capturer
        return Err(e);
      }
    }
  }

  Ok(())
}

fn action_loop() -> Result<()> {
  let mut capturer = DxgiFrameCapturer::new()?;

  // Попробуй проинициализировать Enigo без unwrap
  let mut enigo = Enigo::new(&Settings::default()).map_err(|e| {
    windows::core::Error::new(
      windows::core::HRESULT(0x80004005u32 as i32),
      format!("{:?}", e),
    )
  })?;

  let class_name: Vec<u16> = "GxWindowClass".encode_utf16().chain(Some(0)).collect();
  let class_ptr = PCWSTR(class_name.as_ptr());

  println!("Запуск цикла мониторинга...");

  while KEEP_RUNNING.load(Ordering::Relaxed) {
    while PAUSED.load(Ordering::Relaxed) {
      std::thread::sleep(std::time::Duration::from_millis(10));
    }
    unsafe {
      if let Ok(hwnd) = FindWindowW(class_ptr, PCWSTR::null()) {
        let active_hwnd = GetForegroundWindow();
        if hwnd == active_hwnd {
          if let Err(e) = process_action(&mut capturer, &mut enigo, hwnd) {
            eprintln!("Критическая ошибка: {}. Пересоздаем...", e);

            drop(capturer);

            loop {
              match DxgiFrameCapturer::new() {
                Ok(new_cap) => {
                  capturer = new_cap;
                  println!("Дубликатор успешно пересоздан.");
                  break; // Выходим из внутреннего цикла пересоздания
                }
                Err(err) => {
                  eprintln!("Не удалось пересоздать: {}. Повтор через 1 сек...", err);
                  sleep(Duration::from_secs(1));
                }
              }
            }
          }
        }
      }
    }
    sleep(Duration::from_millis(600)); // Задержка итерации
  }
  Ok(())
}

static KEEP_RUNNING: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn low_level_keyboard_proc(
  n_code: i32,
  w_param: WPARAM,
  l_param: LPARAM,
) -> LRESULT {
  if n_code == HC_ACTION as i32 {
    let kb = unsafe { *(l_param.0 as *const KBDLLHOOKSTRUCT) };

    match w_param.0 as u32 {
      WM_KEYDOWN => match kb.vkCode {
        // F2 — старт / стоп потока
        code if code == VK_F2.0 as u32 => {
          let is_running = KEEP_RUNNING.load(Ordering::Relaxed);

          if !is_running {
            KEEP_RUNNING.store(true, Ordering::Relaxed);
            thread::spawn(|| {
              let _ = action_loop();
            });
          } else {
            KEEP_RUNNING.store(false, Ordering::Relaxed);
          }
        }

        // F3 — пауза при удержании
        code if code == VK_LSHIFT.0 as u32 => {
          PAUSED.store(true, Ordering::Relaxed);
        }

        _ => {}
      },

      WM_KEYUP => match kb.vkCode {
        // Отпускаем F3 — продолжаем
        code if code == VK_LSHIFT.0 as u32 => {
          PAUSED.store(false, Ordering::Relaxed);
        }
        _ => {}
      },

      _ => {}
    }
  }
  unsafe { CallNextHookEx(None, n_code, w_param, l_param) }
}

fn main() -> Result<()> {
  unsafe {
    // Теперь '?' работает, так как функция возвращает Result
    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0)?;

    let mut msg = MSG::default();

    // В новых версиях GetMessageW возвращает BOOL,
    // метод .as_bool() — самый надежный способ проверки
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
      let _ = TranslateMessage(&msg);
      DispatchMessageW(&msg);
    }

    // UnhookWindowsHookEx также возвращает Result в свежих биндингах
    UnhookWindowsHookEx(hook)?;
  }

  Ok(())
}
