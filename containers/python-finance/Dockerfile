FROM python:3.12-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1

RUN useradd --create-home --shell /usr/sbin/nologin hestia \
    && python -m pip install \
      matplotlib==3.9.4 \
      numpy==2.2.1 \
      pandas==2.2.3 \
      pyarrow==18.1.0 \
      scipy==1.14.1

USER hestia
WORKDIR /workspace
