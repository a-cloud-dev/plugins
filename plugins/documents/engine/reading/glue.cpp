#include <tesseract/baseapi.h>
#include <allheaders.h>
#include <cstring>
#include <memory>

namespace tesseract {
void hurry();
}

using tesseract::TessBaseAPI;

extern "C" {
void *reading_start(const char *model, int size) {
  setMsgSeverity(L_SEVERITY_NONE);
  auto api = std::make_unique<TessBaseAPI>();
  tesseract::hurry();
  if (api->Init(model, size, "model", tesseract::OEM_LSTM_ONLY, nullptr, 0, nullptr, nullptr, false, nullptr) != 0) return nullptr;
  api->SetVariable("debug_file", "/dev/null");
  api->SetPageSegMode(tesseract::PSM_SINGLE_LINE);
  return api.release();
}

void reading_page(void *reader, const unsigned char *grey, int width, int height, int dots) {
  auto *api = static_cast<TessBaseAPI *>(reader);
  api->SetImage(grey, width, height, 1, width);
  api->SetSourceResolution(dots);
}

int reading_line(void *reader, int left, int top, int width, int height, char *out, int most) {
  auto *api = static_cast<TessBaseAPI *>(reader);
  api->SetRectangle(left, top, width, height);
  if (api->Recognize(nullptr) != 0) return -1;
  const std::unique_ptr<char[]> text(api->GetUTF8Text());
  if (!text) return 0;
  const int size = static_cast<int>(std::strlen(text.get()));
  if (size > most) return -1;
  std::memcpy(out, text.get(), size);
  return size;
}

int reading_sureness(void *reader) { return static_cast<TessBaseAPI *>(reader)->MeanTextConf(); }

void reading_clear(void *reader) { static_cast<TessBaseAPI *>(reader)->Clear(); }

void reading_end(void *reader) { delete static_cast<TessBaseAPI *>(reader); }
}
