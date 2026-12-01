-- Migration: Prepaid accumulative Supporter months via Flow /payment/create
ALTER TABLE public.profiles
  ADD COLUMN IF NOT EXISTS supporter_period_start TIMESTAMPTZ,
  ADD COLUMN IF NOT EXISTS supporter_expires_at TIMESTAMPTZ;

ALTER TABLE public.flow_invoices_transactions
  ADD COLUMN IF NOT EXISTS months INTEGER NOT NULL DEFAULT 1,
  ADD COLUMN IF NOT EXISTS flow_token TEXT UNIQUE,
  ADD COLUMN IF NOT EXISTS credited BOOLEAN NOT NULL DEFAULT FALSE;
