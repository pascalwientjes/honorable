import { migrateVenues } from './venue-migration.js';
import { migrateCalendar } from './calendar-migration.js';
let sql;
let ready;
export async function database() {
  const url = process.env.DATABASE_URL || process.env.POSTGRES_URL || process.env.POSTGRES_DATABASE_URL || process.env.POSTGRESS_DATABASE_URL;
  if (!url) throw new Error('Database is not configured');
  if (!sql) {
    const { neon } = await import('@neondatabase/serverless');
    sql = neon(url);
  }
  ready ||= initialize().catch(error => { ready = null; throw error; });
  await ready;
  return sql;
}
async function initialize() {
  await sql`CREATE TABLE IF NOT EXISTS calendar_events (id TEXT PRIMARY KEY, data JSONB NOT NULL, updated_by TEXT NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
  await sql`CREATE TABLE IF NOT EXISTS calendar_series (id TEXT PRIMARY KEY, data JSONB NOT NULL, updated_by TEXT NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
  await sql`CREATE TABLE IF NOT EXISTS calendar_venues (id TEXT PRIMARY KEY, data JSONB NOT NULL, updated_by TEXT NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
  await sql`CREATE TABLE IF NOT EXISTS calendar_migrations (version TEXT PRIMARY KEY, applied_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
  await sql`CREATE TABLE IF NOT EXISTS admin_sessions (token TEXT PRIMARY KEY, subject TEXT NOT NULL, auth_key TEXT NOT NULL, verified BOOLEAN NOT NULL DEFAULT false, attempts INTEGER NOT NULL DEFAULT 0, last_otp BIGINT NOT NULL DEFAULT -1, expires_at TIMESTAMPTZ NOT NULL)`;
  await sql`CREATE TABLE IF NOT EXISTS admin_otp_limits (subject TEXT PRIMARY KEY, attempts INTEGER NOT NULL DEFAULT 0, reset_at TIMESTAMPTZ NOT NULL DEFAULT now(), last_otp BIGINT NOT NULL DEFAULT -1)`;
  await migrateCalendar(sql);
  await migrateVenues(sql);
}
