FROM python:3.13-slim
# tesseract reads order screenshots, pdftotext reads PDFs. Both run only inside this container.
RUN apt-get update \
 && apt-get install -y --no-install-recommends tesseract-ocr poppler-utils \
 && rm -rf /var/lib/apt/lists/* \
 && pip install --no-cache-dir --root-user-action=ignore "cryptography>=46,<60"   # checks passkey signatures
