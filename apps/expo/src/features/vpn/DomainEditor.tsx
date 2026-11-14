import { observer } from "mobx-react-lite";
import { StyleSheet, Text, TextInput, View } from "react-native";
import type { VpnProfile } from "@control-plane/core/vpn-store";
import { vpnStore } from "@control-plane/core/vpn-store";
import { Button } from "../../common/Button";
import { shared } from "../../common/styles";
import { Switch } from "../../common/Switch";
import { useColors } from "../../common/theme";

/** The domain editor of a profile. It shows only after a press on "Edit". */
export const DomainEditor = observer(function DomainEditor({
  profile,
  onDone,
}: {
  profile: VpnProfile;
  onDone: () => void;
}) {
  const colors = useColors();
  const { id } = profile;
  return (
    <View style={styles.editor}>
      {profile.domains.map((entry) => (
        <View key={`${entry.source}:${entry.domain}`} style={shared.line}>
          <Text style={[shared.body, shared.grow, { color: colors.ink }]}>{entry.domain}</Text>
          {entry.source === "company" ? (
            <Switch
              label={`Use ${entry.domain}`}
              value={entry.enabled}
              onColor={colors.accent}
              onChange={(enabled) => void vpnStore.setDomainEnabled(id, entry.domain, enabled)}
            />
          ) : (
            <Button
              label="Remove"
              look="text"
              onPress={() => void vpnStore.removeDomain(id, entry.domain)}
            />
          )}
        </View>
      ))}
      <View style={shared.line}>
        <TextInput
          accessibilityLabel={`New domain for ${id}`}
          autoCapitalize="none"
          autoCorrect={false}
          placeholder="example.com"
          placeholderTextColor={colors.ink3}
          style={[shared.input, { backgroundColor: colors.surface, color: colors.ink }]}
          value={vpnStore.draftFor(id)}
          onChangeText={(text) => vpnStore.setDraft(id, text)}
          onSubmitEditing={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
        <Button
          label="Add"
          look="onInset"
          onPress={() => void vpnStore.addDomain(id, vpnStore.draftFor(id))}
        />
      </View>
      <View style={shared.line}>
        <Button
          label="Reset to company list"
          look="text"
          onPress={() => void vpnStore.resetDomains(id)}
        />
        <View style={shared.grow} />
        <Button label="Done" look="textAccent" onPress={onDone} />
      </View>
    </View>
  );
});

const styles = StyleSheet.create({ editor: { gap: 4, maxWidth: 380 } });
