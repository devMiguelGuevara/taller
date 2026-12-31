//! Los mensajes de las librerías están escritos en turco. Aquí está su versión en español.
//! La prueba de abajo recorre el código de las librerías y falla si aparece uno sin traducir.

const TEXTOS: &[(&str, &str)] = &[
    // rf-archive
    ("Oluşturulamadı: {path}", "No se pudo crear: {path}"),
    ("Arşiv girdisi okunamadı: {name}", "No se pudo leer un elemento del archivo comprimido: {name}"),
    ("Arşiv girdisi okunamadı: {display}", "No se pudo leer un elemento del archivo comprimido: {display}"),
    ("Arşiv kaydedilemedi: {path}", "No se pudo guardar el archivo comprimido: {path}"),
    ("Desteklenmeyen arşiv türü: {path}", "Tipo de archivo comprimido no admitido: {path}"),
    ("Desteklenmeyen arşiv türü", "Tipo de archivo comprimido no admitido"),
    ("Tar girdisi okunamadı", "No se pudo leer un elemento del TAR"),
    ("Tar okunamadı", "No se pudo leer el TAR"),
    ("7z oluşturulamadı", "No se pudo crear el 7z"),
    ("Eklenecek öğe yok", "No hay nada que añadir"),
    ("Silinecek öğe yok", "No hay nada que borrar"),
    ("Geçersiz ad", "Nombre no válido"),
    ("Öğe bulunamadı", "No se encontró el elemento"),
    ("Bu adda bir öğe zaten var", "Ya existe un elemento con ese nombre"),
    ("Bu arşiv biçimi düzenlenemez", "Este tipo de archivo comprimido no se puede modificar"),
    ("Arşiv güncellenemedi: {path}", "No se pudo actualizar el archivo comprimido: {path}"),
    ("Zip dosyası okunamadı", "No se pudo leer el ZIP"),
    ("Zip girdisi okunamadı", "No se pudo leer un elemento del ZIP"),
    ("Zip girdi adı çözülemedi", "No se pudo interpretar el nombre de un elemento del ZIP"),
    ("Zip girdisi kopyalanamadı", "No se pudo copiar un elemento del ZIP"),
    ("7z'ye yazılamadı: {name}", "No se pudo escribir en el 7z: {name}"),
    ("Arşiv yazılamadı", "No se pudo escribir el archivo comprimido"),
    ("Tar bağlantısı okunamadı", "No se pudo leer un enlace del TAR"),
    ("Kopyalanamadı: {name}", "No se pudo copiar: {name}"),
    ("Arşiv açılamadı: {path}", "No se pudo abrir el archivo comprimido: {path}"),
    ("ISO okunamadı: {error}", "No se pudo leer la ISO: {error}"),
    ("ISO okunamadı (bozuk olabilir): {error}", "No se pudo leer la ISO (puede estar dañada): {error}"),
    ("UDF okunamadı: {error}", "No se pudo leer el UDF: {error}"),
    ("ISO klasör ağacı çok derin", "La ISO tiene demasiados niveles de carpetas"),
    ("ISO klasörü okunamadı: {error}", "No se pudo leer una carpeta de la ISO: {error}"),
    ("ISO çok fazla girdi içeriyor", "La ISO tiene demasiados elementos"),
    ("ISO dosyası açılamadı: {error}", "No se pudo abrir un archivo de la ISO: {error}"),
    ("Bu arşiv parolalı", "El archivo comprimido tiene contraseña"),
    ("Parola yanlış", "Contraseña incorrecta"),
    ("Arşiv girdisi bildirdiğinden çok daha büyük açılıyor; durduruldu", "Un elemento ocupa mucho más de lo que declaraba; se detuvo"),
    ("Güvensiz arşiv girdisi (bağlantı): {name}", "Elemento no seguro (enlace): {name}"),
    ("Güvensiz arşiv girdisi (mutlak yol): {name}", "Elemento no seguro (ruta absoluta): {name}"),
    ("Güvensiz arşiv girdisi (yol geçişi): {name}", "Elemento no seguro (sale de la carpeta): {name}"),
    ("Güvensiz arşiv girdisi (geçersiz ad): {name}", "Elemento no seguro (nombre no válido): {name}"),
    ("Tar arşivinde çok fazla girdi var", "El TAR tiene demasiados elementos"),
    ("Sıkıştırılmış dosya okunamadı", "No se pudo leer el archivo comprimido"),
    ("7z arşivi okunamadı", "No se pudo leer el 7z"),
    ("Klasör oluşturulamadı: {path}", "No se pudo crear la carpeta: {path}"),
    ("Dosya oluşturulamadı: {path}", "No se pudo crear el archivo: {path}"),
    ("Yazılamadı: {path}", "No se pudo escribir: {path}"),
    ("Yazılamadı: {target}", "No se pudo escribir: {target}"),
    ("Klasör okunamadı: {path}", "No se pudo leer la carpeta: {path}"),
    ("Geçersiz dosya adı", "Nombre de archivo no válido"),
    ("Kaynak bulunamadı: {path}", "No se encontró el origen: {path}"),
    ("Geçersiz kaynak yolu", "Ruta de origen no válida"),
    ("Sıkıştırılacak öğe yok", "No hay nada que comprimir"),
    ("Bu biçim parolayı desteklemiyor", "Este formato no admite contraseña"),
    ("Dosya açılamadı: {path}", "No se pudo abrir el archivo: {path}"),
    ("Dosya açılamadı: {path}: {error}", "No se pudo abrir el archivo: {path}: {error}"),
    ("Okunamadı: {path}", "No se pudo leer: {path}"),
    ("Dosya okunamadı: {path}", "No se pudo leer el archivo: {path}"),
    ("Arşiv dosyası okunamadı: {error}", "No se pudo leer el archivo comprimido: {error}"),
    ("Bu dosya bir arşiv değil ya da başı bozuk.", "No es un archivo comprimido o su principio está dañado."),
    (
        "Bu, RAR 1.3/1.4 biçiminde çok eski bir arşiv (1990'lar); rustyfiles bu biçimi açmıyor. WinRAR ya da 7-Zip açabilir.",
        "Es un RAR 1.3/1.4, muy antiguo (años 90), y no se admite. WinRAR o 7-Zip pueden abrirlo.",
    ),
    (
        "Arşiv bozuk ya da yarım inmiş; yeniden indirmeyi deneyin. (Ayrıntı: {what})",
        "El archivo comprimido está dañado o a medio descargar; prueba a descargarlo otra vez. (Detalle: {what})",
    ),
    (
        "\"{name}\" bozuk çıktı (sağlama tutmuyor). Arşiv hasarlı olabilir; yeniden indirmeyi deneyin.",
        "«{name}» está dañado (no coincide la suma de verificación). Prueba a descargar otra vez el archivo comprimido.",
    ),
    ("Bu arşiv parola ile korunuyor.", "El archivo comprimido está protegido con contraseña."),
    ("Parola yanlış.", "Contraseña incorrecta."),
    (
        "Bu arşiv RAR 1.5/2.0'ın eski şifrelemesini kullanıyor; rustyfiles bunu açmıyor. WinRAR ya da 7-Zip açabilir.",
        "Usa el cifrado antiguo de RAR 1.5/2.0, que no se admite. WinRAR o 7-Zip pueden abrirlo.",
    ),
    (
        "Çok parçalı arşivin bir parçası eksik. Bütün parçaları (.part1.rar, .part2.rar… ya da .rar, .r00, .r01…) aynı klasöre koyup tekrar deneyin.",
        "Falta una parte. Pon todas las partes (.part1.rar, .part2.rar… o .rar, .r00, .r01…) en la misma carpeta y vuelve a probar.",
    ),
    ("4 GB'tan büyük sözlük (RAR 7)", "diccionario de más de 4 GB (RAR 7)"),
    ("bilinmeyen RAR sıkıştırma yöntemi", "método de compresión RAR desconocido"),
    ("parçalara bölünmüş ZIP", "ZIP dividido en partes"),
    (
        "ZIP sıkıştırma ya da şifreleme yöntemi (PKWARE güçlü şifreleme olabilir)",
        "método de compresión o cifrado del ZIP (puede ser el cifrado fuerte de PKWARE)",
    ),
    ("ZIP AES şifreleme gücü", "nivel de cifrado AES del ZIP"),
    ("şifreleme yöntemi", "método de cifrado"),
    ("boyutu kayıtlı olmayan dosyalar", "archivos sin tamaño registrado"),
    ("bilinmeyen başlık türü", "tipo de cabecera desconocido"),
    ("7z sıkıştırma yöntemi ya da başlık biçimi", "método de compresión o formato de cabecera del 7z"),
    ("Bu arşiv henüz desteklenmeyen bir özellik kullanıyor: {feature}.", "Usa algo que todavía no se admite: {feature}."),
    (
        "Yeterli yer yok: arşiv {need} olarak açılıyor, hedefte {free} boş yer var.",
        "No hay espacio suficiente: ocupará {need} y en el destino quedan {free}.",
    ),
    ("yazıcı durdu", "se detuvo la escritura"),
    ("Yazma hatası", "Error al escribir"),
    ("İptal edildi", "Cancelado"),
    // rf-core, organizador
    ("Şablonun ürettiği ad geçerli bir Windows adı değil", "El nombre resultante no es válido en Windows"),
    ("Yeni yol çok uzun", "La ruta nueva es demasiado larga"),
    ("Dosyanın tarihi bilinmiyor", "No se conoce la fecha del archivo"),
    ("Aynı adlı çok fazla dosya var", "Hay demasiados archivos con el mismo nombre"),
    (
        "Hedef klasör korunuyor (Windows, Program Files, AppData ya da uygulamanın klasörü)",
        "La carpeta de destino está protegida (Windows, Archivos de programa, AppData o la del propio programa)",
    ),
    ("Kurala bir ad verin", "La regla necesita un nombre"),
    ("İzlenecek klasörü seçin", "La carpeta de la regla debe ser una ruta completa, como C:\\Users\\Ana\\Downloads"),
    ("Boş bir koşul var: değerini yazın ya da koşulu kaldırın", "Hay una condición vacía: escribe su valor o quítala"),
    ("Hedefi belirtin", "Falta el destino"),
    ("Bilinmeyen değişken", "Variable desconocida"),
    ("Hedef şablonu geçersiz: yasak karakter ya da \"..\" var", "El destino no es válido: tiene un carácter prohibido o «..»"),
    ("Yeni ad şablonu bir dosya adı olmalı: klasör ayracı içeremez", "El nombre nuevo debe ser solo un nombre, sin barras de carpeta"),
    ("Geri Dönüşüm Kutusu'na göndermek için en az bir koşul ekleyin", "Para enviar a la papelera hace falta al menos una condición"),
    ("Bir sürücünün kökü düzenlenemez: daha belirli bir klasör seçin", "No se puede organizar la raíz de una unidad: elige una carpeta concreta"),
    ("Windows klasörü düzenlenemez", "No se puede organizar la carpeta de Windows"),
    ("Program Files klasörleri düzenlenemez", "No se pueden organizar las carpetas de Archivos de programa"),
    (
        "Kullanıcı klasörünün kendisi düzenlenemez: İndirilenler gibi bir alt klasör seçin",
        "No se puede organizar la carpeta de usuario entera: elige una de dentro, como Descargas",
    ),
    (
        "AppData klasörü düzenlenemez: uygulamaların ayarları orada durur",
        "No se puede organizar AppData: ahí guardan sus ajustes los programas",
    ),
    ("rustyfiles'ın kendi ayar ve veri klasörü düzenlenemez", "No se puede organizar la carpeta de datos del propio programa"),
    ("resim", "imagen"),
    ("video", "vídeo"),
    ("ses", "audio"),
    ("belge", "documento"),
    ("arşiv", "comprimido"),
    ("program", "programa"),
    ("diğer", "otro"),
    ("adında “{x}” geçen", "con «{x}» en el nombre"),
    ("adı “{x}” ile başlayan", "cuyo nombre empieza por «{x}»"),
    ("adı “{x}” ile biten", "cuyo nombre termina en «{x}»"),
    ("adı “{x}” desenine uyan", "cuyo nombre encaja con «{x}»"),
    ("uzantısı {x} olan", "con extensión {x}"),
    ("türü {x} olan", "de tipo {x}"),
    ("boyutu {x}'den büyük olan", "de más de {x}"),
    ("boyutu {x}'den küçük olan", "de menos de {x}"),
    ("değiştirilme tarihi {x} günden eski olan", "modificados hace más de {x} días"),
    ("değiştirilme tarihi {x} günden yeni olan", "modificados hace menos de {x} días"),
    ("oluşturulma tarihi {x} günden eski olan", "creados hace más de {x} días"),
    ("oluşturulma tarihi {x} günden yeni olan", "creados hace menos de {x} días"),
    ("yeniden adlandır: {x}", "renombrar como {x}"),
    ("Geri Dönüşüm Kutusu'na gönder", "a la papelera"),
    ("tüm dosyalar", "todos los archivos"),
    ("ve", "y"),
    ("veya", "o"),
    ("{c} dosyalar", "archivos {c}"),
];

/// La versión en español de un mensaje de las librerías; si no la hay, el original.
pub fn es(original: &'static str) -> &'static str {
    TEXTOS.iter().find(|(o, _)| *o == original).map_or(original, |(_, t)| *t)
}

/// Pone el traductor en las librerías. Se llama una vez, al empezar.
pub fn instalar() {
    rf_archive::tr::set_translator(es);
    rf_core::tr::set_translator(es);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    /// Los textos `marca"..."` del código que no es de prueba.
    fn textos_en(dir: &Path, marca: &str, fuera: &mut BTreeSet<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                textos_en(&p, marca, fuera);
                continue;
            }
            let todo = std::fs::read_to_string(&p).unwrap();
            let codigo = todo.split("#[cfg(test)]\nmod ").next().unwrap();
            let mut resto = codigo.to_string();
            resto = resto.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
            let mut r = resto.as_str();
            while let Some(i) = r.find(marca) {
                r = r[i + marca.len()..].trim_start();
                let Some(cuerpo) = r.strip_prefix('"') else { continue };
                let mut texto = String::new();
                let mut cs = cuerpo.chars();
                while let Some(c) = cs.next() {
                    match c {
                        '"' => break,
                        '\\' => texto.extend(cs.next()),
                        c => texto.push(c),
                    }
                }
                fuera.insert(texto);
                r = cuerpo;
            }
        }
    }

    fn huecos(s: &str) -> BTreeSet<&str> {
        s.split('{').skip(1).filter_map(|x| x.split('}').next()).collect()
    }

    #[test]
    fn todos_los_mensajes_tienen_version_en_espanol() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates");
        let mut textos = BTreeSet::new();
        textos_en(&crates.join("rf-archive/src"), "tr(", &mut textos);
        textos_en(&crates.join("rf-core/src/organize"), "T!(", &mut textos);
        assert!(textos.len() > 110, "solo se encontraron {}: la búsqueda no funciona", textos.len());
        let faltan: Vec<_> = textos.iter().filter(|t| !TEXTOS.iter().any(|(o, _)| o == t)).collect();
        assert!(faltan.is_empty(), "sin traducir: {faltan:#?}");
    }

    #[test]
    fn las_traducciones_conservan_los_huecos() {
        for (o, t) in TEXTOS {
            assert_eq!(huecos(o), huecos(t), "{o}");
            assert_eq!(TEXTOS.iter().filter(|(x, _)| x == o).count(), 1, "repetido: {o}");
        }
    }
}
