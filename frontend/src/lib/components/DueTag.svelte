<script lang="ts">
  import type {DueInfo} from '#lib/equipment.ts';
  import {i18n} from '#lib/i18n.ts';

  interface Props {
    due: DueInfo | undefined;
  }

  const {due}: Props = $props();
</script>

{#if due === undefined}
  -
{:else if due.status === 'overdue'}
  <span class="tag is-danger" title={$i18n.t('maintenance.prose--overdue')}>
    <i class="fa-solid fa-triangle-exclamation"></i>&nbsp;{due.date}
  </span>
{:else if due.status === 'soon'}
  <span class="tag is-warning" title={$i18n.t('maintenance.prose--due-soon')}>{due.date}</span>
{:else}
  {due.date}
{/if}
