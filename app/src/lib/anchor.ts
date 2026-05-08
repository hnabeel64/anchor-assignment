import { computed } from 'vue';
import { AnchorProvider, Program, type Idl } from '@coral-xyz/anchor';
import { clusterApiUrl, Connection, PublicKey } from '@solana/web3.js';
import { useAnchorWallet, useWallet } from 'solana-wallets-vue';

import votingIdl from '../idl/voting_system.json';
import messageIdl from '../idl/message_board.json';
import piggyIdl from '../idl/piggy_bank.json';

export const connection = new Connection(
  import.meta.env.VITE_SOLANA_RPC_URL || clusterApiUrl('devnet'),
  'confirmed'
);

type IdlWithAddress = Idl & { address?: string; metadata?: { address?: string } };

function programIdFrom(idl: IdlWithAddress, envName: string): PublicKey {
  const value = import.meta.env[envName] || idl.address || idl.metadata?.address;
  if (!value || value === '11111111111111111111111111111111') {
    throw new Error(`${envName} is missing. Set it in app/.env after deploying.`);
  }
  return new PublicKey(value);
}

export function useAnchorPrograms() {
  const anchorWallet = useAnchorWallet();
  const wallet = useWallet();

  const provider = computed(() => {
    if (!anchorWallet.value) return null;
    return new AnchorProvider(connection, anchorWallet.value, {
      commitment: 'confirmed',
      preflightCommitment: 'confirmed',
    });
  });

  const votingProgramId = computed(() => programIdFrom(votingIdl as IdlWithAddress, 'VITE_VOTING_PROGRAM_ID'));
  const messageProgramId = computed(() => programIdFrom(messageIdl as IdlWithAddress, 'VITE_MESSAGE_PROGRAM_ID'));
  const piggyProgramId = computed(() => programIdFrom(piggyIdl as IdlWithAddress, 'VITE_PIGGY_PROGRAM_ID'));

  const votingProgram = computed(() => {
    if (!provider.value) return null;
    return new Program(
      { ...(votingIdl as Idl), address: votingProgramId.value.toBase58() },
      provider.value
    );
  });

  const messageProgram = computed(() => {
    if (!provider.value) return null;
    return new Program(
      { ...(messageIdl as Idl), address: messageProgramId.value.toBase58() },
      provider.value
    );
  });

  const piggyProgram = computed(() => {
    if (!provider.value) return null;
    return new Program(
      { ...(piggyIdl as Idl), address: piggyProgramId.value.toBase58() },
      provider.value
    );
  });

  return {
    connection,
    wallet,
    publicKey: wallet.publicKey,
    provider,
    votingProgram,
    messageProgram,
    piggyProgram,
    votingProgramId,
    messageProgramId,
    piggyProgramId,
  };
}
