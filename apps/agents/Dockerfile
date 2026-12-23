# Service FastAPI d'Acrom. Les modèles d'embeddings sont dans l'image : rien à télécharger au premier message.
FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt
RUN python -c "from fastembed import TextEmbedding as T, ImageEmbedding as I; \
T('sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2', cache_dir='/models'); \
T('Qdrant/clip-ViT-B-32-text', cache_dir='/models'); I('Qdrant/clip-ViT-B-32-vision', cache_dir='/models')"
ENV HF_HUB_OFFLINE=1
COPY app ./app
USER nobody
EXPOSE 8000
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
