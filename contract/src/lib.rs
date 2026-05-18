#![no_std]

use soroban_sdk::{contractimpl, contracttype, Address, Env};

#[contracttype]
pub struct AgentMetadata {
    pub name: String,
    pub creator: Address,
    pub price_per_call: i128,
    pub verification_tier: u32,
    pub active: bool,
}

pub struct AgentRegistry;

#[contractimpl]
impl AgentRegistry {
    pub fn register_agent(
        env: Env,
        agent_id: String,
        name: String,
        creator: Address,
        price_per_call: i128,
    ) {
        let agent = AgentMetadata {
            name,
            creator,
            price_per_call,
            verification_tier: 0,
            active: true,
        };
        env.storage().set(&agent_id, &agent);
    }

    pub fn get_agent(env: Env, agent_id: String) -> AgentMetadata {
        env.storage()
            .get(&agent_id)
            .unwrap_or_else(|| panic!("agent not found"))
    }

    pub fn set_verification_tier(env: Env, agent_id: String, tier: u32) {
        let mut agent: AgentMetadata = env
            .storage()
            .get(&agent_id)
            .unwrap_or_else(|| panic!("agent not found"));
        agent.verification_tier = tier;
        env.storage().set(&agent_id, &agent);
    }

    pub fn deactivate_agent(env: Env, agent_id: String) {
        let mut agent: AgentMetadata = env
            .storage()
            .get(&agent_id)
            .unwrap_or_else(|| panic!("agent not found"));
        agent.active = false;
        env.storage().set(&agent_id, &agent);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Env as _, Address, Env};

    #[test]
    fn register_and_read_agent() {
        let env = Env::default();
        let creator = Address::from_contract_id(&env, &[1, 2, 3, 4]);
        let agent_id = "agent-001".to_string();
        let name = "Example Agent".to_string();
        let price_per_call = 100;

        AgentRegistry::register_agent(
            env.clone(),
            agent_id.clone(),
            name.clone(),
            creator.clone(),
            price_per_call,
        );

        let agent = AgentRegistry::get_agent(env.clone(), agent_id.clone());

        assert_eq!(agent.name, name);
        assert_eq!(agent.creator, creator);
        assert_eq!(agent.price_per_call, price_per_call);
        assert_eq!(agent.verification_tier, 0);
        assert!(agent.active);
    }

    #[test]
    fn set_verification_tier_and_deactivate() {
        let env = Env::default();
        let creator = Address::from_contract_id(&env, &[1, 2, 3, 4]);
        let agent_id = "agent-002".to_string();

        AgentRegistry::register_agent(
            env.clone(),
            agent_id.clone(),
            "Test Agent".to_string(),
            creator,
            250,
        );

        AgentRegistry::set_verification_tier(env.clone(), agent_id.clone(), 2);
        let mut agent = AgentRegistry::get_agent(env.clone(), agent_id.clone());
        assert_eq!(agent.verification_tier, 2);

        AgentRegistry::deactivate_agent(env.clone(), agent_id.clone());
        agent = AgentRegistry::get_agent(env.clone(), agent_id);
        assert!(!agent.active);
    }
}
