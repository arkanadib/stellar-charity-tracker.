#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data untuk kampanye donasi
#[contracttype]
#[derive(Clone, Debug)]
pub struct Campaign {
    pub id: u64,
    pub title: String,
    pub target_amount: u128,
    pub current_amount: u128,
    pub is_active: bool,
}

// Storage key unik
const CAMPAIGN_DATA: Symbol = symbol_short!("CH_DATA");

#[contract]
pub struct CharityContract;

#[contractimpl]
impl CharityContract {
    // 1. Mengambil semua daftar kampanye donasi
    pub fn get_all_campaigns(env: Env) -> Vec<Campaign> {
        env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env))
    }

    // 2. Membuat kampanye donasi baru
    pub fn create_campaign(env: Env, title: String, target: u128) -> String {
        let mut campaigns: Vec<Campaign> = env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));
        
        let new_campaign = Campaign {
            id: env.prng().gen::<u64>(),
            title,
            target_amount: target,
            current_amount: 0,
            is_active: true,
        };
        
        campaigns.push_back(new_campaign);
        env.storage().instance().set(&CAMPAIGN_DATA, &campaigns);
        
        String::from_str(&env, "Kampanye donasi berhasil dibuat!")
    }

    // 3. Menambahkan donasi ke kampanye tertentu berdasarkan ID
    pub fn donate(env: Env, id: u64, amount: u128) -> String {
        let mut campaigns: Vec<Campaign> = env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));

        for i in 0..campaigns.len() {
            let mut campaign = campaigns.get(i).unwrap();
            if campaign.id == id {
                if !campaign.is_active {
                    return String::from_str(&env, "Maaf, kampanye ini sudah ditutup");
                }

                campaign.current_amount += amount;
                
                // Jika target tercapai, otomatis nonaktifkan kampanye
                if campaign.current_amount >= campaign.target_amount {
                    campaign.is_active = false;
                }

                campaigns.set(i, campaign);
                env.storage().instance().set(&CAMPAIGN_DATA, &campaigns);
                return String::from_str(&env, "Terima kasih atas donasi Anda!");
            }
        }

        String::from_str(&env, "Kampanye tidak ditemukan")
    }
}

mod test;