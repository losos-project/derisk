# ocrs' two models, with which derisk-redact reads a screenshot's
# text to black out its secrets: one finds the words, the other
# reads each line. ocrs publishes them at unversioned URLs, so the
# hashes are the pin. derisk finds them in share/derisk/ocr beside
# its bin; the tests, in $DERISK_OCR_MODELS.
{ pkgs }:
pkgs.linkFarm "ocrs-models" [
  {
    name = "text-detection.onnx";
    path = pkgs.fetchurl {
      url = "https://ocrs-models.s3-accelerate.amazonaws.com/text-detection.onnx";
      hash = "sha256-qReyPb2VJLRl336SJkGz/ymBYj303tWgI0AE7y/ufP4=";
    };
  }
  {
    name = "text-recognition.onnx";
    path = pkgs.fetchurl {
      url = "https://ocrs-models.s3-accelerate.amazonaws.com/text-recognition.onnx";
      hash = "sha256-hsFFwu25bIyu1bHruPRNcGQIkiIRRRwwnGJRV91gYcU=";
    };
  }
]
