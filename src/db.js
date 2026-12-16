// Connexion SQLite (module intégré à Node, aucune dépendance native).
// ⚠️ La base est ouverte dès que ce module est importé.
import { DatabaseSync } from 'node:sqlite'

const file = process.env.DB_FILE ?? new URL('../billetterie.sqlite', import.meta.url).pathname

export const db = new DatabaseSync(file)

db.exec(`
  CREATE TABLE IF NOT EXISTS concerts (
    id               TEXT PRIMARY KEY,
    name             TEXT NOT NULL,
    capacity_fosse   INTEGER NOT NULL,
    capacity_gradin  INTEGER NOT NULL,
    base_price_cents INTEGER NOT NULL
  );
  CREATE TABLE IF NOT EXISTS reservations (
    id               TEXT PRIMARY KEY,
    concert_id       TEXT NOT NULL REFERENCES concerts(id),
    category         TEXT NOT NULL,
    quantity         INTEGER NOT NULL,
    buyer_id         TEXT NOT NULL,
    status           TEXT NOT NULL,      -- 'PENDING' | 'PAID' | 'EXPIRED'
    unit_price_cents INTEGER NOT NULL,
    expires_at       INTEGER NOT NULL,   -- epoch ms
    paid_at          INTEGER             -- epoch ms
  );
`)
