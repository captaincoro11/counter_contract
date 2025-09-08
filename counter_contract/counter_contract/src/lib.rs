use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info,AccountInfo},
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
    entrypoint
};

entrypoint!(counter_contract);

#[derive(BorshDeserialize,BorshSerialize)]
enum InstructionType {
    Increment(u32),
    Decrement(u32)
}

#[derive(BorshDeserialize,BorshSerialize)]
struct Counter {
    count: u32
}


pub fn counter_contract (
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8]
) -> ProgramResult {
    let acc = next_account_info(&mut accounts.iter())?;

    let instruction_type = InstructionType::try_from_slice(instruction_data)?;
     let mut counter_data = Counter:: try_from_slice(&acc.data.borrow())?;
    match instruction_type {
        InstructionType::Decrement(value)=>{
            msg!("Executing Decrease");
            counter_data.count -= value;
        },
        InstructionType::Increment(va)=>{
            msg!("Executing Increase");
            counter_data.count += va;
        }
    }

    counter_data.serialize(&mut *acc.data.borrow_mut());
    msg!("Counter updated to {}",counter_data.count);
    Ok(())

}
