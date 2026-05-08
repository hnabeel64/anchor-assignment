<script setup lang="ts">
import { ref } from 'vue';
import { WalletMultiButton } from 'solana-wallets-vue';
import PiggyBankView from './components/PiggyBankView.vue';
import MessageBoardView from './components/MessageBoardView.vue';
import VotingSystemView from './components/VotingSystemView.vue';

type Tab = 'piggy' | 'message' | 'voting';
const active = ref<Tab>('piggy');
</script>

<template>
  <main class="shell">
    <section class="header">
      <div class="brand">
        <h1>Anchor Devnet Suite</h1>
        <p>One Vue app for Piggy Bank, Message Board, and Voting System.</p>
      </div>
      <WalletMultiButton dark />
    </section>

    <nav class="nav">
      <button :class="{ active: active === 'piggy' }" @click="active = 'piggy'">Piggy Bank</button>
      <button :class="{ active: active === 'message' }" @click="active = 'message'">Message Program</button>
      <button :class="{ active: active === 'voting' }" @click="active = 'voting'">Voting System</button>
    </nav>

    <PiggyBankView v-if="active === 'piggy'" />
    <MessageBoardView v-if="active === 'message'" />
    <VotingSystemView v-if="active === 'voting'" />
  </main>
</template>
