import gymnasium as gym
from gymnasium import spaces
import numpy as np
import pandas as pd
import random

class MerchantEnv(gym.Env):
    """
    Custom Environment that follows gym interface.
    This simulates a series of merchant profile evaluations.
    """
    metadata = {'render_modes': ['console']}

    def __init__(self, data_path=None):
        super(MerchantEnv, self).__init__()
        
        # Action space: 0 (Approve), 1 (Flag/Investigate), 2 (Block)
        self.action_space = spaces.Discrete(3)
        
        # Observation space: 5 continuous variables
        # merchant_age_days, total_transactions, total_volume_usd, unique_countries, chargeback_rate
        high = np.array([
            10000,      # max age
            1000000,    # max transactions
            100000000,  # max volume
            300,        # max countries
            1.0         # max chargeback rate
        ], dtype=np.float32)
        
        self.observation_space = spaces.Box(low=0, high=high, dtype=np.float32)

        # Load data
        if data_path:
            self.df = pd.read_csv(data_path)
            self.data = self.df.to_dict('records')
        else:
            self.data = []
            
        self.current_step = 0
        self.max_steps = len(self.data) if self.data else 1000
        self.episode_length = 100
        self.steps_in_episode = 0

    def reset(self, seed=None, options=None):
        super().reset(seed=seed)
        self.steps_in_episode = 0
        if not self.data:
            self._generate_random_sample()
        else:
            self.current_step = random.randint(0, self.max_steps - 1)
            self.current_merchant = self.data[self.current_step]
            
        return self._get_obs(), {}

    def _generate_random_sample(self):
        # Generate a random sample on the fly if no data provided
        is_anomalous = random.random() < 0.05
        if is_anomalous:
            # Anomalous
            self.current_merchant = {
                "merchant_age_days": random.randint(1, 30),
                "total_transactions": random.uniform(40000, 60000),
                "total_volume_usd": random.uniform(4000000, 6000000),
                "unique_countries": random.randint(15, 50),
                "chargeback_rate": random.uniform(0.06, 0.1),
                "is_anomalous_label": 1
            }
        else:
            # Normal
            self.current_merchant = {
                "merchant_age_days": random.randint(1, 3650),
                "total_transactions": random.uniform(500, 1500),
                "total_volume_usd": random.uniform(30000, 70000),
                "unique_countries": random.randint(1, 10),
                "chargeback_rate": random.uniform(0.0, 0.01),
                "is_anomalous_label": 0
            }

    def _get_obs(self):
        obs = np.array([
            self.current_merchant["merchant_age_days"],
            self.current_merchant["total_transactions"],
            self.current_merchant["total_volume_usd"],
            self.current_merchant["unique_countries"],
            self.current_merchant["chargeback_rate"]
        ], dtype=np.float32)
        return obs

    def step(self, action):
        is_anomalous = self.current_merchant.get("is_anomalous_label", 0) == 1
        reward = 0
        
        # 0: Approve, 1: Flag, 2: Block
        if action == 0: # Approve
            if is_anomalous:
                reward = -50.0  # False negative (High penalty for approving fraud)
            else:
                reward = 10.0   # True negative (Good business)
        elif action == 1: # Flag
            if is_anomalous:
                reward = 20.0   # Good flag
            else:
                reward = -10.0  # False positive flag (Customer friction)
        elif action == 2: # Block
            if is_anomalous:
                reward = 50.0   # True positive (Saved money)
            else:
                reward = -50.0  # False positive block (Lost customer)

        # Move to next step (random sample if we are streaming, or next in data)
        self.current_step += 1
        self.steps_in_episode += 1
        
        terminated = False
        truncated = False
        
        if self.data:
            if self.current_step >= self.max_steps:
                self.current_step = 0
            self.current_merchant = self.data[self.current_step]
        else:
            self._generate_random_sample()
            
        if self.steps_in_episode >= self.episode_length:
            truncated = True
            
        info = {
            "is_anomalous": is_anomalous,
            "action": int(action),
            "reward": float(reward)
        }
        
        return self._get_obs(), reward, terminated, truncated, info

    def render(self):
        print(f"Merchant: {self.current_merchant}, Action needed")
