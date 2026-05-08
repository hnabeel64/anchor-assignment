<script setup lang="ts">
import { computed, ref } from 'vue';
import { Keypair, PublicKey, SystemProgram } from '@solana/web3.js';
import { useAnchorPrograms } from '../lib/anchor';
import { clearKey, readKey, saveKey, shortKey } from '../lib/utils';

const STORAGE_KEY = 'anchor-suite:last-poll';
const { publicKey, votingProgram } = useAnchorPrograms();

const question = ref('Should we learn Anchor with Vue?');
const pollAddress = ref(readKey(STORAGE_KEY));
const poll = ref<any | null>(null);
const loading = ref(false);
const status = ref('');
const error = ref('');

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

async function fetchPoll() {
  if (!votingProgram.value || !pollAddress.value) return;
  poll.value = await votingProgram.value.account.poll.fetch(new PublicKey(pollAddress.value));
}

async function createPoll() {
  await run(async () => {
    if (!votingProgram.value || !publicKey.value) throw new Error('Connect wallet first.');
    const pollKeypair = Keypair.generate();

    const sig = await votingProgram.value.methods
      .createPoll(question.value)
      .accounts({
        poll: pollKeypair.publicKey,
        creator: publicKey.value,
        systemProgram: SystemProgram.programId,
      })
      .signers([pollKeypair])
      .rpc();

    pollAddress.value = pollKeypair.publicKey.toBase58();
    saveKey(STORAGE_KEY, pollAddress.value);
    await fetchPoll();
    status.value = `Poll created. Signature: ${sig}`;
  });
}

async function vote(choice: boolean) {
  await run(async () => {
    if (!votingProgram.value || !pollAddress.value) throw new Error('Create or load a poll first.');
    const sig = await votingProgram.value.methods
      .vote(choice)
      .accounts({ poll: new PublicKey(pollAddress.value) })
      .rpc();
    await fetchPoll();
    status.value = `Vote submitted. Signature: ${sig}`;
  });
}

async function closePoll() {
  await run(async () => {
    if (!votingProgram.value || !publicKey.value || !pollAddress.value) throw new Error('Create or load a poll first.');
    const sig = await votingProgram.value.methods
      .closePoll()
      .accounts({ poll: new PublicKey(pollAddress.value), creator: publicKey.value })
      .rpc();
    await fetchPoll();
    status.value = `Poll closed. Signature: ${sig}`;
  });
}

function clearPoll() {
  poll.value = null;
  pollAddress.value = '';
  clearKey(STORAGE_KEY);
}
</script>

<template>
  <section class="grid">
    <div class="card">
      <h2>Voting System</h2>
      <p class="muted">Creates a keypair-based Poll account, then lets connected wallets vote yes/no.</p>

      <div class="field">
        <label>Question</label>
        <textarea v-model="question" maxlength="200" />
      </div>

      <div class="row">
        <button class="primary" :disabled="!isConnected || loading" @click="createPoll">Create Poll</button>
        <button class="secondary" :disabled="!pollAddress || loading" @click="fetchPoll">Load Poll</button>
        <button class="secondary" :disabled="!pollAddress || loading" @click="clearPoll">Clear Local Poll</button>
      </div>
    </div>

    <div class="card">
      <h2>Current Poll</h2>
      <div class="field">
        <label>Poll Address</label>
        <input v-model="pollAddress" placeholder="Paste a Poll public key" />
      </div>

      <div v-if="poll" class="grid">
        <div class="kpi">Yes Votes<strong>{{ poll.yesVotes?.toString?.() ?? poll.yesVotes }}</strong></div>
        <div class="kpi">No Votes<strong>{{ poll.noVotes?.toString?.() ?? poll.noVotes }}</strong></div>
      </div>

      <p v-if="poll" class="code">Creator: {{ shortKey(poll.creator?.toBase58?.() || String(poll.creator)) }}</p>
      <p v-if="poll" class="muted">Question: {{ poll.question }}</p>
      <p v-if="poll" class="muted">Closed: {{ poll.isClosed ? 'Yes' : 'No' }}</p>

      <div class="row">
        <button class="primary" :disabled="!pollAddress || loading" @click="vote(true)">Vote Yes</button>
        <button class="secondary" :disabled="!pollAddress || loading" @click="vote(false)">Vote No</button>
        <button class="danger" :disabled="!pollAddress || loading" @click="closePoll">Close Poll</button>
      </div>
    </div>
  </section>

  <p v-if="status" class="success">{{ status }}</p>
  <p v-if="error" class="error">{{ error }}</p>
</template>
