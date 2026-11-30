-- Migration: Flow Chile Subscriptions & Supporter Badge
-- Description: Creates flow_customers, flow_subscriptions, flow_invoices_transactions,
--              flow_webhook_events, and adds is_supporter / supporter_since to profiles.

-- 1. Extend public.profiles with supporter badge flags
ALTER TABLE public.profiles
  ADD COLUMN IF NOT EXISTS is_supporter BOOLEAN NOT NULL DEFAULT FALSE,
  ADD COLUMN IF NOT EXISTS supporter_since TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_profiles_is_supporter
  ON public.profiles (is_supporter)
  WHERE is_supporter = TRUE;

-- 2. Flow Customers
CREATE TABLE IF NOT EXISTS public.flow_customers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL UNIQUE REFERENCES public.profiles(id) ON DELETE CASCADE,
  flow_customer_id TEXT NOT NULL UNIQUE,
  email TEXT NOT NULL,
  pay_mode TEXT NOT NULL DEFAULT 'manual',
  credit_card_type TEXT,
  last4_card_digits TEXT,
  register_token TEXT,
  raw_response JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 3. Flow Subscriptions
CREATE TABLE IF NOT EXISTS public.flow_subscriptions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id UUID NOT NULL REFERENCES public.profiles(id) ON DELETE CASCADE,
  flow_subscription_id TEXT NOT NULL UNIQUE,
  flow_plan_id TEXT NOT NULL,
  flow_customer_id TEXT NOT NULL,
  status INTEGER NOT NULL DEFAULT 1,
  morose INTEGER NOT NULL DEFAULT 0,
  amount INTEGER NOT NULL DEFAULT 5000,
  currency TEXT NOT NULL DEFAULT 'CLP',
  period_start TIMESTAMPTZ,
  period_end TIMESTAMPTZ,
  next_invoice_date TIMESTAMPTZ,
  cancel_at_period_end BOOLEAN NOT NULL DEFAULT FALSE,
  thank_you_email_sent BOOLEAN NOT NULL DEFAULT FALSE,
  raw_response JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_flow_subscriptions_user_id
  ON public.flow_subscriptions (user_id);

CREATE INDEX IF NOT EXISTS idx_flow_subscriptions_period_end
  ON public.flow_subscriptions (period_end)
  WHERE cancel_at_period_end = TRUE;

-- 4. Flow Invoices & Transactions
CREATE TABLE IF NOT EXISTS public.flow_invoices_transactions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  subscription_id UUID REFERENCES public.flow_subscriptions(id) ON DELETE SET NULL,
  user_id UUID NOT NULL REFERENCES public.profiles(id) ON DELETE CASCADE,
  flow_invoice_id BIGINT UNIQUE,
  flow_order BIGINT,
  amount NUMERIC(12, 4) NOT NULL DEFAULT 5000,
  currency TEXT NOT NULL DEFAULT 'CLP',
  status INTEGER NOT NULL DEFAULT 0,
  paid_at TIMESTAMPTZ,
  raw_payload JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_flow_invoices_user_id
  ON public.flow_invoices_transactions (user_id);

-- 5. Flow Webhook Events (Audit log)
CREATE TABLE IF NOT EXISTS public.flow_webhook_events (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  token TEXT,
  event_type TEXT,
  raw_payload JSONB NOT NULL,
  processed BOOLEAN NOT NULL DEFAULT FALSE,
  error_message TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 6. Row Level Security (RLS)
ALTER TABLE public.flow_customers ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.flow_subscriptions ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.flow_invoices_transactions ENABLE ROW LEVEL SECURITY;
ALTER TABLE public.flow_webhook_events ENABLE ROW LEVEL SECURITY;

-- Users can only read their own Flow records; all writes go through service_role
CREATE POLICY "Users can view own flow_customers"
  ON public.flow_customers FOR SELECT
  USING (auth.uid() = user_id);

CREATE POLICY "Users can view own flow_subscriptions"
  ON public.flow_subscriptions FOR SELECT
  USING (auth.uid() = user_id);

CREATE POLICY "Users can view own flow_invoices_transactions"
  ON public.flow_invoices_transactions FOR SELECT
  USING (auth.uid() = user_id);
