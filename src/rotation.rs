pub struct Coordinates {
  pub x: i32,
  pub y: i32,
}

pub struct Spell {
  pub name: &'static str,
  pub coordinates: Coordinates,
  pub key: Option<enigo::Key>,
}

pub const DH: [Spell; 10] = [
  Spell {
    // если горит, то церь нельзя атакова
    // поэтому будет вечно break на старте цикла
    name: "Допустимая цель",
    coordinates: Coordinates { x: 1162, y: 762 },
    key: None,
  },
  Spell {
    name: "Прерывание заклинания",
    coordinates: Coordinates { x: 1364, y: 762 },
    key: Some(enigo::Key::F12),
  },
  Spell {
    name: "Извержение скверны",
    coordinates: Coordinates { x: 1430, y: 762 },
    key: Some(enigo::Key::F6),
  },
  Spell {
    name: "Клинок скверны",
    coordinates: Coordinates { x: 1406, y: 762 },
    key: Some(enigo::Key::F5),
  },
  Spell {
    name: "Бросок боевого клинка",
    coordinates: Coordinates { x: 1386, y: 762 },
    key: Some(enigo::Key::F1),
  },
  Spell {
    name: "Кольцо хаоса",
    coordinates: Coordinates { x: 1340, y: 762 },
    key: Some(enigo::Key::F3),
  },
  Spell {
    name: "Пронзающий взгляд",
    coordinates: Coordinates { x: 1227, y: 762 },
    key: Some(enigo::Key::F8),
  },
  Spell {
    name: "Танец клинков",
    coordinates: Coordinates { x: 1251, y: 762 },
    key: Some(enigo::Key::F9),
  },
  Spell {
    name: "Удар хаоса",
    coordinates: Coordinates { x: 1204, y: 762 },
    key: Some(enigo::Key::F10),
  },
  Spell {
    name: "Артефакт",
    coordinates: Coordinates { x: 1295, y: 762 },
    key: Some(enigo::Key::F11),
  },
];
