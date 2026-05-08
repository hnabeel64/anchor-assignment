<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import * as anchor from '@coral-xyz/anchor';
import { PublicKey, SystemProgram } from '@solana/web3.js';
import { useAnchorPrograms } from '../lib/anchor';
import { lamportsToSol, solToLamports, shortKey } from '../lib/utils';

const { connection, publicKey, piggyProgram, piggyProgramId } = useAnchorPrograms();

const nickname = ref('My SOL Jar');
const goalSol = ref('1');
const depositSol = ref('0.1');
const withdrawSol = ref('0.05');
const bank = ref<any | null>(null);
const bankBalance = ref(0);
const loading = ref(false);
const status = ref('');
const error = ref('');

const pda = computed(() => {
  if (!publicKey.value) return null;
  const [addr] = PublicKey.findProgramAddressSync(
    [Buffer.from('piggy_bank'), publicKey.value.toBuffer()],
    piggyProgramId.value
  );
  return addr;
});

const isConnected = computed(() => !!publicKey.value);

async function run(fn: () => Promise<void>) {
  loading.value = true;
  status.value = '';
  error.value = '';
  try {
    await fn();
  } catch (e: any) {
    error.value = e?.message || String(e);
  } finally {
    loading.value = false;
  }
}

async function fetchBank() {
  if (!piggyProgram.value || !pda.value) return;
  try {
    bank.value = await piggyProgram.value.account.piggyBank.fetch(pda.value);
    bankBalance.value = await connection.getBalance(pda.value, 'confirmed');
  } catch {
    bank.value = null;
    bankBalance.value = 0;
  }
}

async function createBank() {
  await run(async () => {
    if (!piggyProgram.value || !publicKey.value || !pda.value) throw new Error('Connect wallet first.');
    const goalLamports = solToLamports(goalSol.value);
    const sig = await piggyProgram.value.methods
      .createBank(nickname.value, new anchor.BN(goalLamports))
      .accounts({
        piggyBank: pda.value,
        owner: publicKey.value,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    await fetchBank();
    status.value = `Piggy bank created. Signature: ${sig}`;
  });
}

async function deposit() {
  await run(async () => {
    if (!piggyProgram.value || !publicKey.value || !pda.value) throw new Error('Connect wallet first.');
    const amount = solToLamports(depositSol.value);
    const sig = await piggyProgram.value.methods
      .deposit(new anchor.BN(amount))
      .accounts({
        piggyBank: pda.value,
        owner: publicKey.value,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
    await fetchBank();
    status.value = `Deposit complete. Signature: ${sig}`;
  });
}

async function withdraw() {
  await run(async () => {
    if (!piggyProgram.value || !publicKey.value || !pda.value) throw new Error('Connect wallet first.');
    const amount = solToLamports(withdrawSol.value);
    const sig = await piggyProgram.value.methods
      .withdraw(new anchor.BN(amount))
      .accounts({ piggyBank: pda.value, owner: publicKey.value })
      .rpc();
    await fetchBank();
    status.value = `Withdrawal complete. Signature: ${sig}`;
  });
}

watch(publicKey, () => fetchBank(), { immediate: true });
</script>

<template>
  <section class="grid">
    <div class="card">
      <h2>Piggy Bank</h2>
      <p class="muted">One PDA-based SOL savings account per wallet on devnet.</p>

      <p v-if="pda" class="code">Bank PDA: {{ pda.toBase58() }}</p>
      <p v-else class="notice">Connect your wallet to derive your Piggy Bank PDA.</p>

      <div class="field">
        <label>Nickname</label>
        <input v-model="nickname" maxlength="32" />
      </div>

      <div class="field">
        <label>Goal Amount in SOL</label>
        <input v-model="goalSol" type="number" min="0" step="0.01" />
      </div>

      <div class="row">
        <button class="primary" :disabled="!isConnected || loading" @click="createBank">Create Bank</button>
        <button class="secondary" :disabled="!isConnected || loading" @click="fetchBank">Refresh</button>
      </div>
    </div>

    <div class="card">
      <h2>Bank Status</h2>

      <template v-if="bank">
        <div class="grid">
          <div class="kpi">Balance<strong>{{ lamportsToSol(bankBalance) }} SOL</strong></div>
          <div class="kpi">Goal<strong>{{ lamportsToSol(Number(bank.goalAmount)) }} SOL</strong></div>
          <div class="kpi">Total Deposited<strong>{{ lamportsToSol(Number(bank.totalDeposited)) }} SOL</strong></div>
          <div class="kpi">Withdrawals<strong>{{ bank.withdrawalCount }}</strong></div>
        </div>
        <p class="code">Owner: {{ shortKey(bank.owner?.toBase58?.() || String(bank.owner)) }}</p>
        <p class="muted">Nickname: {{ bank.nickname }}</p>
      </template>

      <p v-else class="notice">No Piggy Bank found for this wallet yet. Create one first.</p>

      <div class="field">
        <label>Deposit SOL</label>
        <input v-model="depositSol" type="number" min="0" max="10" step="0.01" />
      </div>
      <button class="primary" :disabled="!bank || loading" @click="deposit">Deposit</button>

      <div class="field" style="margin-top: 14px;">
        <label>Withdraw SOL</label>
        <input v-model="withdrawSol" type="number" min="0" step="0.01" />
      </div>
      <button class="danger" :disabled="!bank || loading" @click="withdraw">Withdraw</button>
    </div>
  </section>

  <p v-if="status" class="success">{{ status }}</p>
  <p v-if="error" class="error">{{ error }}</p>
</template>
