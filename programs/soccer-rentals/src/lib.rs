use anchor_lang::prelude::*;

declare_id!("FnfezMyMnAa9p8Bccn4mBB1D1yQ2u8uuyigboHDWiFsi"); // Cambia esto tras el build

#[program]
pub mod soccer_rentals {
    use super::*;

    // 1. CREATE: Crear una nueva cancha
    pub fn create_field(ctx: Context<CreateField>, name: String, price: u64) -> Result<()> {
        let field = &mut ctx.accounts.field;
        field.owner = *ctx.accounts.owner.key;
        field.name = name;
        field.price = price;
        field.is_available = true;
        msg!("Cancha creada con éxito!");
        Ok(())
    }

    // 2. UPDATE: Actualizar disponibilidad o precio
    pub fn update_field(ctx: Context<UpdateField>, new_price: u64, available: bool) -> Result<()> {
        let field = &mut ctx.accounts.field;
        field.price = new_price;
        field.is_available = available;
        msg!("Cancha actualizada.");
        Ok(())
    }

    // 3. DELETE: Eliminar (Cerrar cuenta y recuperar SOL)
    pub fn delete_field(_ctx: Context<DeleteField>) -> Result<()> {
        msg!("Cancha eliminada del sistema.");
        Ok(())
    }
}

// --- Contextos de las Instrucciones ---

#[derive(Accounts)]
#[instruction(name: String)]
pub struct CreateField<'info> {
    // Calculamos espacio: 8 (discrim.) + 32 (pubkey) + (4 + 20 nombre) + 8 (u64) + 1 (bool)
    #[account(init, payer = owner, space = 8 + 32 + 24 + 8 + 1)]
    pub field: Account<'info, Field>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateField<'info> {
    #[account(mut, has_one = owner)] // Solo el dueño puede editar
    pub field: Account<'info, Field>,
    pub owner: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeleteField<'info> {
    #[account(mut, has_one = owner, close = owner)] // Cierra la cuenta y envía el SOL al dueño
    pub field: Account<'info, Field>,
    pub owner: Signer<'info>,
}

// --- Estado de la Cuenta ---

#[account]
pub struct Field {
    pub owner: Pubkey,      // 32 bytes
    pub name: String,       // 4 bytes (prefijo) + largo del string
    pub price: u64,         // 8 bytes (precio por hora en lamports)
    pub is_available: bool, // 1 byte
}
