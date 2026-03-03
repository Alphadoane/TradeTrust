import os
import shutil
import json
import time

class ModelRegistry:
    def __init__(self, models_dir="models"):
        self.models_dir = models_dir
        self.registry_file = os.path.join(models_dir, "registry.json")
        self.active_model_name = "ppo_merchant_rl.zip"
        self.stable_model_name = "ppo_merchant_rl_stable.zip"
        self._ensure_registry()

    def _ensure_registry(self):
        if not os.path.exists(self.registry_file):
            self._save_registry({
                "active_version": "v1.0.0",
                "stable_version": "v1.0.0",
                "last_rollback": None,
                "history": []
            })

    def _load_registry(self):
        with open(self.registry_file, 'r') as f:
            return json.load(f)

    def _save_registry(self, data):
        with open(self.registry_file, 'w') as f:
            json.dump(data, f, indent=4)

    def promote_to_stable(self):
        """Promotes the current active model to the stable checkpoint."""
        active_path = os.path.join(self.models_dir, self.active_model_name)
        stable_path = os.path.join(self.models_dir, self.stable_model_name)
        
        if not os.path.exists(active_path):
            raise FileNotFoundError("Active model not found. Cannot promote to stable.")
            
        shutil.copy2(active_path, stable_path)
        
        registry = self._load_registry()
        registry["stable_version"] = registry["active_version"]
        registry["history"].append({
            "action": "promoted_to_stable",
            "version": registry["active_version"],
            "timestamp": time.time()
        })
        self._save_registry(registry)
        return True

    def rollback_to_stable(self):
        """Rolls back the active model to the last known stable checkpoint."""
        active_path = os.path.join(self.models_dir, self.active_model_name)
        stable_path = os.path.join(self.models_dir, self.stable_model_name)
        
        if not os.path.exists(stable_path):
            raise FileNotFoundError("Stable model not found. Cannot rollback.")
            
        shutil.copy2(stable_path, active_path)
        
        registry = self._load_registry()
        registry["active_version"] = registry["stable_version"]
        registry["last_rollback"] = time.time()
        registry["history"].append({
            "action": "rollback",
            "target_version": registry["stable_version"],
            "timestamp": time.time()
        })
        self._save_registry(registry)
        return True

    def register_new_training(self, new_version_tag):
        """Logs a new experimental training run."""
        registry = self._load_registry()
        registry["history"].append({
            "action": "new_training",
            "previous_version": registry["active_version"],
            "new_version": new_version_tag,
            "timestamp": time.time()
        })
        registry["active_version"] = new_version_tag
        self._save_registry(registry)

    def get_status(self):
        return self._load_registry()

# Initialize global registry instance
registry = ModelRegistry()
