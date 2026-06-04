"""DTN Vector Index Service — Route similarity search using Qdrant."""

import os
from contextlib import asynccontextmanager

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from qdrant_client import QdrantClient
from qdrant_client.models import Distance, VectorParams, PointStruct

QDRANT_URL = os.getenv("QDRANT_URL", "http://qdrant:6333")
COLLECTION_NAME = "dtn_routes"
VECTOR_SIZE = 384  # all-MiniLM-L6-v2 dimension

client: QdrantClient = None


@asynccontextmanager
async def lifespan(app: FastAPI):
    global client
    client = QdrantClient(url=QDRANT_URL)

    # Create collection if it doesn't exist
    collections = client.get_collections().collections
    if not any(c.name == COLLECTION_NAME for c in collections):
        client.create_collection(
            collection_name=COLLECTION_NAME,
            vectors_config=VectorParams(size=VECTOR_SIZE, distance=Distance.COSINE),
        )

    yield
    client.close()


app = FastAPI(title="DTN Vector Index", lifespan=lifespan)


class RouteEmbedding(BaseModel):
    route_id: str
    source_node: str
    destination_node: str
    intermediate_nodes: list[str]
    hop_count: int
    estimated_latency_ms: int
    estimated_reliability: float
    metadata: dict = {}


class SearchRequest(BaseModel):
    source_node: str
    destination_node: str
    limit: int = 5
    min_similarity: float = 0.5


class SearchResult(BaseModel):
    route_id: str
    score: float
    source_node: str
    destination_node: str
    intermediate_nodes: list[str]
    hop_count: int


def compute_route_vector(route: RouteEmbedding) -> list[float]:
    """Compute a feature vector for a route.
    
    In production, use sentence-transformers for semantic embedding.
    For now, use a simple feature-based vector.
    """
    import hashlib
    import struct

    # Create a deterministic vector from route features
    seed = int(hashlib.md5(
        f"{route.source_node}:{route.destination_node}:{route.hop_count}".encode()
    ).hexdigest()[:8], 16)

    import random
    rng = random.Random(seed)
    vector = [rng.gauss(0, 1) for _ in range(VECTOR_SIZE)]

    # Normalize
    norm = sum(x**2 for x in vector) ** 0.5
    return [x / norm for x in vector]


@app.get("/health")
async def health():
    return {"status": "healthy", "service": "dtn-vector-index"}


@app.post("/api/v1/vector/index")
async def index_route(route: RouteEmbedding):
    """Index a route for similarity search."""
    vector = compute_route_vector(route)

    point = PointStruct(
        id=hash(route.route_id) % (2**63),
        vector=vector,
        payload={
            "route_id": route.route_id,
            "source_node": route.source_node,
            "destination_node": route.destination_node,
            "intermediate_nodes": route.intermediate_nodes,
            "hop_count": route.hop_count,
            "estimated_latency_ms": route.estimated_latency_ms,
            "estimated_reliability": route.estimated_reliability,
        },
    )

    client.upsert(collection_name=COLLECTION_NAME, points=[point])

    return {"indexed": True, "route_id": route.route_id}


@app.post("/api/v1/vector/search")
async def search_similar_routes(req: SearchRequest):
    """Find routes similar to the given source-destination pair."""
    temp_route = RouteEmbedding(
        route_id="query",
        source_node=req.source_node,
        destination_node=req.destination_node,
        intermediate_nodes=[],
        hop_count=1,
        estimated_latency_ms=0,
        estimated_reliability=1.0,
    )
    vector = compute_route_vector(temp_route)

    results = client.search(
        collection_name=COLLECTION_NAME,
        query_vector=vector,
        limit=req.limit,
    )

    return {
        "routes": [
            SearchResult(
                route_id=r.payload.get("route_id", ""),
                score=r.score,
                source_node=r.payload.get("source_node", ""),
                destination_node=r.payload.get("destination_node", ""),
                intermediate_nodes=r.payload.get("intermediate_nodes", []),
                hop_count=r.payload.get("hop_count", 0),
            )
            for r in results
            if r.score >= req.min_similarity
        ]
    }


@app.delete("/api/v1/vector/{route_id}")
async def delete_route(route_id: str):
    """Remove a route from the index."""
    client.delete(
        collection_name=COLLECTION_NAME,
        points_selector=[hash(route_id) % (2**63)],
    )
    return {"deleted": True, "route_id": route_id}
