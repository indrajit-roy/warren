import { observer } from "mobx-react-lite";
import { useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { vpnStore } from "@tinytunl/core/vpn-store";
import { Button } from "../../common/Button";
import { Collapsible } from "../../common/Collapsible";
import { ErrorNote } from "../../common/ErrorNote";
import { shared, uiFont } from "../../common/styles";
import { useColors } from "../../common/theme";
import { AddProfile } from "./AddProfile";
import { ProfileRow } from "./ProfileRow";

/** The VPN part of the screen: the heading, the "add a profile" bar and the profile list. */
export const VpnSection = observer(function VpnSection() {
  const colors = useColors();
  const [isAdding, setIsAdding] = useState(false);
  const { view } = vpnStore;
  const profiles = view?.profiles ?? [];
  const hasNoProfiles = view?.profiles.length === 0;
  const errors = [view?.error, vpnStore.commandError].flatMap((error) => (error ? [error] : []));

  return (
    <>
      <View style={[shared.line, styles.head]}>
        <Text accessibilityRole="header" style={[shared.title, { color: colors.ink }]}>
          VPN profiles
        </Text>
        <View style={shared.grow} />
        {!hasNoProfiles && (
          <Button
            label={isAdding ? "Close" : "Add profile"}
            look={isAdding ? "fill" : "accent"}
            onPress={() => setIsAdding(!isAdding)}
          />
        )}
      </View>

      {errors.map((error) => (
        <ErrorNote key={error} text={error} />
      ))}
      <Collapsible isOpen={isAdding || hasNoProfiles}>
        <AddProfile />
      </Collapsible>

      <View style={[shared.surface, styles.list, { backgroundColor: colors.surface }]}>
        {!view && <Text style={[styles.note, { color: colors.ink3 }]}>Loading VPN profiles…</Text>}
        {hasNoProfiles && (
          <Text style={[styles.note, { color: colors.ink3 }]}>
            No profiles yet. Paste a Pritunl link or choose a file above.
          </Text>
        )}
        {profiles.map((profile) => (
          <ProfileRow key={profile.id} profile={profile} />
        ))}
      </View>
      <Text style={[shared.small, styles.foot, { color: colors.ink3 }]}>
        A name that ends in a domain of a profile uses the VPN of that profile. All other names use
        your normal DNS.
      </Text>
    </>
  );
});

const styles = StyleSheet.create({
  head: { minHeight: 28, marginTop: 8, marginBottom: 12 },
  list: { padding: 6 },
  note: { ...uiFont, paddingVertical: 24, textAlign: "center", fontSize: 12 },
  foot: { marginTop: 12, marginHorizontal: 2, fontWeight: "400" },
});
