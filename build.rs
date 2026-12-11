use std::{env, fs, path::Path, path::PathBuf};

// The reader-only part of `COMMON_FILES`, `AZTEC_FILES`, `DATAMATRIX_FILES`,
// `MAXICODE_FILES`, `ONED_FILES`, `PDF417_FILES`, `QRCODE_FILES` and
// `LIBZUECI_FILES` in zxing-cpp/core/CMakeLists.txt with ZXING_READERS=ON,
// ZXING_WRITERS=OFF and ZXING_C_API=ON (libzint is only used by the writers).
const ZXING_CPP_SRC: &[&str] = &[
    "Barcode.cpp",
    "BarcodeFormat.cpp",
    "BitMatrix.cpp",
    "BitMatrixIO.cpp",
    "CharacterSet.cpp",
    "CreateBarcode.cpp",
    "Content.cpp",
    "ECI.cpp",
    "Error.cpp",
    "GTIN.cpp",
    "JSON.cpp",
    "ReadBarcode.cpp",
    "ReedSolomon.cpp",
    "Utf.cpp",
    "WriteBarcode.cpp",
    "ZXingCpp.cpp",
    "ZXingC.cpp",
    "BitArray.cpp",
    "HRI.cpp",
    "BinaryBitmap.cpp",
    "BitSource.cpp",
    "ConcentricFinder.cpp",
    "GlobalHistogramBinarizer.cpp",
    "GridSampler.cpp",
    "LocalGrid.cpp",
    "HybridBinarizer.cpp",
    "MultiFormatReader.cpp",
    "PerspectiveTransform.cpp",
    "ResultPoint.cpp",
    "TextDecoder.cpp",
    "WhiteRectDetector.cpp",

    "aztec/AZDecoder.cpp",
    "aztec/AZDetector.cpp",
    "aztec/AZReader.cpp",

    "datamatrix/DMBitLayout.cpp",
    "datamatrix/DMVersion.cpp",
    "datamatrix/DMDataBlock.cpp",
    "datamatrix/DMDecoder.cpp",
    "datamatrix/DMDetector.cpp",
    "datamatrix/DMReader.cpp",

    "maxicode/MCBitMatrixParser.cpp",
    "maxicode/MCDecoder.cpp",
    "maxicode/MCReader.cpp",

    "oned/ODUPCEANCommon.cpp",
    "oned/ODCodabarReader.cpp",
    "oned/ODCode39Reader.cpp",
    "oned/ODCode93Reader.cpp",
    "oned/ODCode128Reader.cpp",
    "oned/ODDataBarCommon.cpp",
    "oned/ODDataBarReader.cpp",
    "oned/ODDataBarExpandedBitDecoder.cpp",
    "oned/ODDataBarExpandedReader.cpp",
    "oned/ODDataBarLimitedReader.cpp",
    "oned/ODDXFilmEdgeReader.cpp",
    "oned/ODITFReader.cpp",
    "oned/ODTelepenReader.cpp",
    "oned/ODMultiUPCEANReader.cpp",
    "oned/ODReader.cpp",

    "pdf417/ZXBigInteger.cpp",
    "pdf417/PDF417.cpp",
    "pdf417/PDFBarcodeValue.cpp",
    "pdf417/PDFBoundingBox.cpp",
    "pdf417/PDFCodewordDecoder.cpp",
    "pdf417/PDFDecoder.cpp",
    "pdf417/PDFDetectionResult.cpp",
    "pdf417/PDFDetectionResultColumn.cpp",
    "pdf417/PDFDetector.cpp",
    "pdf417/PDFReader.cpp",
    "pdf417/PDFScanningDecoder.cpp",
    "pdf417/MicroPDFReader.cpp",

    "qrcode/QRCodecMode.cpp",
    "qrcode/QRErrorCorrectionLevel.cpp",
    "qrcode/QRVersion.cpp",
    "qrcode/QRBitMatrixParser.cpp",
    "qrcode/QRDataBlock.cpp",
    "qrcode/QRDecoder.cpp",
    "qrcode/QRDetector.cpp",
    "qrcode/QRFormatInformation.cpp",
    "qrcode/QRReader.cpp",

    "libzueci/zueci.c",
];

// `#cmakedefine` / `#cmakedefine01` values of core/Version.h.in for a reader-only build
// with every symbology and the unicode support enabled.
const CMAKE_DEFINES: &[(&str, bool)] = &[
    ("ZXING_READERS", true),
    ("ZXING_WRITERS", false),
    ("ZXING_ENABLE_1D", true),
    ("ZXING_ENABLE_AZTEC", true),
    ("ZXING_ENABLE_DATAMATRIX", true),
    ("ZXING_ENABLE_MAXICODE", true),
    ("ZXING_ENABLE_PDF417", true),
    ("ZXING_ENABLE_QRCODE", true),
    ("ZXING_ENABLE_UNICODE", true),
    ("ZXING_EXPERIMENTAL_API", false),
    ("ZXING_USE_ZINT", false),
];

fn base_build() -> cc::Build {
    let mut build = cc::Build::new();

    build
        .warnings(false)
        .extra_warnings(false);

    build
}

fn is_msvc() -> bool {
    env::var("TARGET").unwrap().ends_with("-msvc")
}

fn cmake_define(name: &str) -> bool {
    CMAKE_DEFINES
        .iter()
        .find(|(define, _)| *define == name)
        .unwrap_or_else(|| panic!("no value for {name} in CMAKE_DEFINES"))
        .1
}

// The quoted value of `set (<name> "<value>")` or `project (ZXing VERSION "<value>")`.
fn cmake_value(cmake_lists: &str, prefix: &str) -> String {
    let line = cmake_lists
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with(prefix))
        .unwrap_or_else(|| panic!("{prefix} not found in core/CMakeLists.txt"));
    line.split('"')
        .nth(1)
        .unwrap_or_else(|| panic!("{prefix} has no quoted value"))
        .to_string()
}

// What cmake's `configure_file(Version.h.in Version.h)` writes into the build directory.
fn write_version_header(core: &Path, out_dir: &Path) {
    let cmake_lists = fs::read_to_string(core.join("CMakeLists.txt")).unwrap();
    let version = cmake_value(&cmake_lists, "project (ZXing VERSION");
    let suffix = cmake_value(&cmake_lists, "set (ZXING_VERSION_SUFFIX");
    let mut parts = version.split('.');
    let mut part = || parts.next().unwrap_or_else(|| panic!("invalid version {version}"));
    let (major, minor, patch) = (part(), part(), part());

    let template = fs::read_to_string(core.join("Version.h.in")).unwrap();
    let mut header = String::new();
    for line in template.lines() {
        let line = if let Some(name) = line.strip_prefix("#cmakedefine01 ") {
            let name = name.trim();
            format!("#define {name} {}", u8::from(cmake_define(name)))
        } else if let Some(name) = line.strip_prefix("#cmakedefine ") {
            let name = name.trim();
            if cmake_define(name) {
                format!("#define {name}")
            } else {
                format!("/* #undef {name} */")
            }
        } else {
            line.replace("@PROJECT_VERSION_MAJOR@", major)
                .replace("@PROJECT_VERSION_MINOR@", minor)
                .replace("@PROJECT_VERSION_PATCH@", patch)
                .replace("@ZXING_VERSION_SUFFIX@", &suffix)
        };
        assert!(!line.contains('@'), "unhandled cmake variable in Version.h.in: {line}");
        header.push_str(&line);
        header.push('\n');
    }

    fs::write(out_dir.join("Version.h"), header).unwrap();
}

fn build_xzing_cpp() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let core = root.join("zxing-cpp").join("core");
    let src = core.join("src");

    let generated = out_dir.join("include");
    fs::create_dir_all(&generated).unwrap();
    write_version_header(&core, &generated);

    // ZXING_PRIVATE_FLAGS of core/CMakeLists.txt
    let cpp_flags: &[&str] = if is_msvc() {
        &["/std:c++20", "/EHsc", "/Zc:__cplusplus", "/utf-8"]
    } else {
        &["-std=c++20"]
    };
    let msvc_defines: &[&str] = if is_msvc() {
        &[
            "_SCL_SECURE_NO_WARNINGS",
            "_CRT_SECURE_NO_WARNINGS",
            "_CRT_NONSTDC_NO_WARNINGS",
            "NOMINMAX",
        ]
    } else {
        &[]
    };

    let mut build = base_build();
    for flag in cpp_flags {
        build.flag(flag);
    }
    for define in msvc_defines {
        build.define(define, None);
    }

    build
        .cpp(true)
        .include(&src)
        .include(&generated)
        .define("ZXING_INTERNAL", None)
        .define("ZXING_C_API", None)
        .define("ZUECI_EMBED_NO_TO_ECI", None)
        .define("NDEBUG", None)
        .files(ZXING_CPP_SRC.iter().map(|f| src.join(f)))
        .compile("zxing-cpp");
}

fn main() {
    // bindings.rs is pre-generated, see the upstream wrappers/rust/build.rs:
    // bindgen zxing-cpp/core/src/ZXingC.h -o src/bindings.rs --no-prepend-enum-name --merge-extern-blocks --use-core --no-doc-comments --no-layout-tests --with-derive-partialeq --allowlist-item "ZXing.*" -- -I$OUT_DIR/include
    build_xzing_cpp();
}
