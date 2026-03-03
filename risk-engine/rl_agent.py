import os
import argparse
from stable_baselines3 import PPO
from stable_baselines3.common.vec_env import DummyVecEnv
from simulation import MerchantEnv

def train_agent():
    print("Setting up simulation environment...")
    
    data_path = "data/synthetic_merchants.csv"
    if not os.path.exists(data_path):
        data_path = None
        print("Dataset not found, starting in generative mode.")
    else:
        print(f"Loading data from {data_path}")

    # Create the environment. Use DummyVecEnv instead of make_vec_env directly for simplicity and compatibility
    def make_env():
        return MerchantEnv(data_path=data_path)
    
    vec_env = DummyVecEnv([make_env])

    print("Initializing PPO Agent...")
    model = PPO("MlpPolicy", vec_env, verbose=1)

    print("Training Agent for 10000 timesteps...")
    model.learn(total_timesteps=10000)

    os.makedirs("models", exist_ok=True)
    save_path = "models/ppo_merchant_rl"
    model.save(save_path)
    print(f"Model saved to {save_path}.zip")

    print("\n--- Testing the trained agent ---")
    env = MerchantEnv(data_path=data_path)
    obs, info = env.reset()
    
    for i in range(10):
        action, _states = model.predict(obs, deterministic=True)
        obs, reward, terminated, truncated, step_info = env.step(int(action))
        
        # Display human-readable action
        action_name = "Approve" if action == 0 else ("Flag" if action == 1 else "Block")
        print(f"Step {i+1}: Action={action_name}, Reward={reward}, Info={step_info}")
        
        if terminated or truncated:
            obs, info = env.reset()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Train PPO RL Agent for Merchant Risk Engine")
    args = parser.parse_args()
    train_agent()
