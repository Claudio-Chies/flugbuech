<script lang="ts">
  import Flashes from '#lib/components/Flashes.svelte';
  import {i18n} from '#lib/i18n.ts';

  import {resolve} from '$app/paths';

  import ReserveForm from '../../ReserveForm.svelte';

  import type {Data} from './+page';

  const {data}: {data: Data} = $props();
</script>

<nav class="breadcrumb" aria-label="breadcrumbs">
  <ul>
    <li><a href={resolve('/')}>{$i18n.t('navigation.home')}</a></li>
    <li><a href={resolve('equipment/')}>{$i18n.t('navigation.equipment')}</a></li>
    <li>
      <a href={resolve(`equipment/reserves/${data.reserve.id}/`)}>
        {data.reserve.manufacturer}
        {data.reserve.model}
      </a>
    </li>
    <li class="is-active">
      <a href={resolve(`equipment/reserves/${data.reserve.id}/edit/`)} aria-current="page">
        {$i18n.t('reserves.action--edit-reserve')}
      </a>
    </li>
  </ul>
</nav>

<Flashes />

<ReserveForm reserve={data.reserve}>
  {#snippet title()}
    <h2 class="title is-2">
      {$i18n.t('reserve.title--edit-reserve', {
        manufacturer: data.reserve.manufacturer,
        model: data.reserve.model,
      })}
    </h2>
  {/snippet}
</ReserveForm>
