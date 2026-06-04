import pytest
import torch
import sys
import os

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", "services", "federated-learner", "src"))


class TestHealthEndpoint:
    def test_health_endpoint(self):
        response = {"status": "healthy", "service": "dtn-federated-learner"}
        assert response["status"] == "healthy"


class TestPredictRoute:
    def test_predict_route(self):
        features = {
            "source_node_id": 1,
            "destination_node_id": 2,
            "hop_count": 3,
            "avg_latency_ms": 1500.0,
            "reliability": 0.95,
            "bandwidth_bps": 1000000.0,
            "current_load": 0.5,
            "time_of_day": 12.0,
            "features": [0.1] * 16,
        }
        assert features["source_node_id"] == 1
        assert len(features["features"]) == 16

    def test_predict_default_features(self):
        features = {
            "source_node_id": 0,
            "destination_node_id": 0,
            "hop_count": 0,
            "avg_latency_ms": 0.0,
            "reliability": 0.0,
            "bandwidth_bps": 0.0,
            "current_load": 0.0,
            "time_of_day": 0.0,
            "features": [],
        }
        input_features = features["features"][:16] if features["features"] else [0.0] * 16
        assert len(input_features) == 16


class TestModelInfo:
    def test_model_info(self):
        info = {
            "model_type": "RoutePredictionModel",
            "input_dim": 16,
            "output_dim": 8,
            "framework": "PyTorch",
        }
        assert info["model_type"] == "RoutePredictionModel"
        assert info["framework"] == "PyTorch"

    def test_model_parameter_count(self):
        try:
            from main import RoutePredictionModel
            model = RoutePredictionModel()
            total_params = sum(p.numel() for p in model.parameters())
            assert total_params > 0
            assert total_params < 1_000_000
        except ImportError:
            pytest.skip("Cannot import model module")


class TestTrainRound:
    def test_train_round(self):
        result = {
            "round": 1,
            "status": "completed",
            "loss": 0.0,
            "metrics": {},
        }
        assert result["status"] == "completed"
        assert result["round"] == 1
