# Pinned, so that a build matches the published image and downloads it. Move it on for each release.
FROM python:3.13-slim@sha256:8ecf205d1da0963036b80808e1d91b2a92c6eb305ecf9e663b5b4934e33d0f1f
# tesseract reads order screenshots, pdftotext reads PDFs. Both run only inside this container.
RUN apt-get update \
 && apt-get install -y --no-install-recommends tesseract-ocr poppler-utils \
 && rm -rf /var/lib/apt/lists/* \
 && pip install --no-cache-dir --root-user-action=ignore "cryptography>=46,<60"   # checks passkey signatures
