<script lang="ts">
  import {onMount} from 'svelte';

  import {requireLogin} from '#lib/auth.ts';
  import Flashes from '#lib/components/Flashes.svelte';
  import {i18n} from '#lib/i18n.ts';
  import {loginState} from '#lib/stores.ts';

  import {resolve} from '$app/paths';

  import ReserveForm from '../ReserveForm.svelte';

  onMount(() => {
    requireLogin($loginState, '/equipment/reserves/add/');
  });
</script>

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li><a href={resolve('equipment/')}>{$i18n.t('navigation.equipment')}</a></li>
    <li class="is-active">
      <a href={resolve('equipment/reserves/add/')} aria-current="page">
        {$i18n.t('reserve.title--add-reserve')}
      </a>
    </li>
  </ul>
</nav>

<Flashes />

<ReserveForm>
  {#snippet title()}
    <h2 class="title is-2">{$i18n.t('reserve.title--add-reserve')}</h2>
  {/snippet}
</ReserveForm>
