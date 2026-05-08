<script setup lang="ts">
import { computed, ref } from 'vue';
import { Keypair, PublicKey, SystemProgram } from '@solana/web3.js';
import { useAnchorPrograms } from '../lib/anchor';
import { clearKey, readKey, saveKey, shortKey } from '../lib/utils';
import { BN } from '@coral-xyz/anchor';

const STORAGE_KEY = 'anchor-suite:last-message';
const { publicKey, messageProgram } = useAnchorPrograms();

const content = ref('Hello from Anchor + Vue on devnet.');
const newContent = ref('Edited message from Vue.');
const messageAddress = ref(readKey(STORAGE_KEY));
const message = ref<any | null>(null);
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

async function fetchMessage() {
  if (!messageProgram.value || !messageAddress.value) return;
  message.value = await messageProgram.value.account.message.fetch(new PublicKey(messageAddress.value));
}

async function postMessage() {
  await run(async () => {
    if (!messageProgram.value || !publicKey.value) throw new Error('Connect wallet first.');
    const messageKeypair = Keypair.generate();
    const timestamp = new BN(Math.floor(Date.now() / 1000));

    const sig = await messageProgram.value.methods
      .postMessage(content.value, timestamp)
      .accounts({
        message: messageKeypair.publicKey,
        author: publicKey.value,
        systemProgram: SystemProgram.programId,
      })
      .signers([messageKeypair])
      .rpc();

    messageAddress.value = messageKeypair.publicKey.toBase58();
    saveKey(STORAGE_KEY, messageAddress.value);
    await fetchMessage();
    status.value = `Message posted. Signature: ${sig}`;
  });
}

async function editMessage() {
  await run(async () => {
    if (!messageProgram.value || !publicKey.value || !messageAddress.value) throw new Error('Load a message first.');
    const sig = await messageProgram.value.methods
      .editMessage(newContent.value)
      .accounts({ message: new PublicKey(messageAddress.value), author: publicKey.value })
      .rpc();
    await fetchMessage();
    status.value = `Message edited. Signature: ${sig}`;
  });
}

async function deleteMessage() {
  await run(async () => {
    if (!messageProgram.value || !publicKey.value || !messageAddress.value) throw new Error('Load a message first.');
    const sig = await messageProgram.value.methods
      .deleteMessage()
      .accounts({ message: new PublicKey(messageAddress.value), author: publicKey.value })
      .rpc();
    clearKey(STORAGE_KEY);
    messageAddress.value = '';
    message.value = null;
    status.value = `Message deleted. Signature: ${sig}`;
  });
}

function clearMessage() {
  message.value = null;
  messageAddress.value = '';
  clearKey(STORAGE_KEY);
}
</script>

<template>
  <section class="grid">
    <div class="card">
      <h2>Message Program</h2>
      <p class="muted">Posts a keypair-based Message account. The original author can edit up to 5 times or close it.</p>

      <div class="field">
        <label>Message content</label>
        <textarea v-model="content" maxlength="280" />
      </div>

      <div class="row">
        <button class="primary" :disabled="!isConnected || loading" @click="postMessage">Post Message</button>
        <button class="secondary" :disabled="!messageAddress || loading" @click="fetchMessage">Load Message</button>
        <button class="secondary" :disabled="!messageAddress || loading" @click="clearMessage">Clear Local Message</button>
      </div>
    </div>

    <div class="card">
      <h2>Current Message</h2>
      <div class="field">
        <label>Message Address</label>
        <input v-model="messageAddress" placeholder="Paste a Message public key" />
      </div>

      <div v-if="message">
        <p class="code">Author: {{ shortKey(message.author?.toBase58?.() || String(message.author)) }}</p>
        <p>{{ message.content }}</p>
        <p class="muted">Timestamp: {{ message.timestamp?.toString?.() ?? message.timestamp }}</p>
        <p class="muted">Edit Count: {{ message.editCount }}</p>
      </div>

      <div class="field">
        <label>New content</label>
        <textarea v-model="newContent" maxlength="280" />
      </div>

      <div class="row">
        <button class="primary" :disabled="!messageAddress || loading" @click="editMessage">Edit Message</button>
        <button class="danger" :disabled="!messageAddress || loading" @click="deleteMessage">Delete Message</button>
      </div>
    </div>
  </section>

  <p v-if="status" class="success">{{ status }}</p>
  <p v-if="error" class="error">{{ error }}</p>
</template>
