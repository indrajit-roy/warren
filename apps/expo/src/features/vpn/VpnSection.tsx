import { observer } from "mobx-react-lite";
import { useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { vpnStore } from "@warren/core/vpn-store";
import { Collapsible } from "../../common/Collapsible";
import { ErrorNote } from "../../common/ErrorNote";
import { shared, uiFont } from "../../common/styles";
import { useColors, useGlass } from "../../common/theme";
import { AddProfile } from "./AddProfile";
import { AddRow } from "./AddRow";
import { ProfileRow } from "./ProfileRow";

/**
 * The VPN part of the screen: one sheet of glass with the profiles, then the row that adds a
 * profile. Below the sheet, one line says which names use a VPN.
 */
export const VpnSection = observer(function VpnSection() {
  const colors = useColors();
  const glass = useGlass();
  const [isAdding, setIsAdding] = useState(false);
  const { view } = vpnStore;
  const profiles = view?.profiles ?? [];
  const hasNoProfiles = view?.profiles.length === 0;
  const errors = [view?.error, vpnStore.commandError].flatMap((error) => (error ? [error] : []));

  return (
    <>
      {errors.map((error) => (
        <ErrorNote key={error} text={error} />
      ))}
      <View style={[styles.sheet, glass]}>
        {!view && <Text style={[styles.note, { color: colors.ink2 }]}>Loading VPN profiles…</Text>}
        {profiles.map((profile) => (
          <ProfileRow key={profile.id} profile={profile} />
        ))}
        {hasNoProfiles ? (
          <Text style={[styles.note, { color: colors.ink2 }]}>
            No profiles yet. Choose a file or paste a link.
          </Text>
        ) : (
          view && <AddRow isOpen={isAdding} onPress={() => setIsAdding(!isAdding)} />
        )}
        <Collapsible isOpen={isAdding || hasNoProfiles}>
          <AddProfile />
        </Collapsible>
      </View>
      <Text style={[shared.small, styles.foot, { color: colors.ink2 }]}>
        Only names in the domains of a profile use its VPN. All other names use your normal DNS.
      </Text>
    </>
  );
});

const styles = StyleSheet.create({
  sheet: { padding: 6, borderRadius: 18 },
  note: { ...uiFont, paddingTop: 20, paddingBottom: 14, paddingHorizontal: 12, fontSize: 13.5 },
  // The note must not go over the large mark at the lower right of the window.
  foot: { marginTop: 16, marginHorizontal: 12, maxWidth: 290 },
});
