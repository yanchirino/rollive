fn main() {
    let root = std::path::Path::new("vendor/speexdsp");
    let sources = [
        "preprocess",
        "mdf",
        "filterbank",
        "fftwrap",
        "kiss_fft",
        "kiss_fftr",
    ];
    let mut build = cc::Build::new();
    build
        .include(root.join("include"))
        .include(root.join("libspeexdsp"))
        .define("FLOATING_POINT", None)
        .define("USE_KISS_FFT", None)
        .define("EXPORT", "")
        .warnings(false);
    for source in sources {
        build.file(root.join("libspeexdsp").join(format!("{source}.c")));
    }
    build.compile("speexdsp");
    println!("cargo::rerun-if-changed=vendor/speexdsp");
}
