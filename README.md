# AutoEnchant for Horizon

Configurable automatic enchantments for items held in either hand and gear equipped in the four armor slots.

## Target

- Horizon Android v1.0.1 / Minecraft Java 26.3
- Horizon client mod SDK pinned to commit `f1a105d`
- Sandboxed WebAssembly component packaged as a `.hmod`

## Build

Pushes to `autoechant-beta` run GitHub Actions. A successful build uploads an artifact named **AutoEnchant-beta** containing `autoechant.hmod`.

## Settings

Open **Options → Mods → AutoEnchant**. Choose a category and tap an enchantment to cycle its level from OFF through its configured maximum and back to OFF. Settings are saved locally by Horizon.

The mod checks the main hand, offhand, and four armor slots. It does not scan or alter the rest of the inventory. It uses quiet commands and a non-additive enchantment modifier so repeated checks do not stack levels or erase unrelated enchantments. Ordinary and enchanted books are not targeted by the item-category checks.

## Beta status

This is an experimental first beta. The automatic slot checks and category matching still need in-game verification on Horizon v1.0.1, especially with non-vanilla items and servers that restrict commands. Do not assume it is suitable for important worlds without a backup.
