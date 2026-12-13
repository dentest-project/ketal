Feature: Untag a feature
  People allowed to write in a project remove tags from its draft features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And the project "Rocket" has the tag "urgent" coloured "#ff0000"
    And the project "Rocket" has the tag "billing" coloured "#00ff00"

  Scenario: Removing a tag from a feature
    Given I am signed in as Alice
    When I want to tag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    And I want to tag the feature with:
      | feature | Sign up |
      | tag     | billing |
    And I want to untag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    Then the answer contains:
      | tags | billing |

  Scenario: The feature does not have the tag
    Given I am signed in as Alice
    When I want to untag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    Then it fails because the feature is not tagged

  Scenario: Only draft features can be untagged
    Given I am signed in as Alice
    When I want to tag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    And I want to mark the feature ready to dev with:
      | feature | Sign up |
    And I want to untag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot untag features
    Given I am signed in as Bob
    When I want to untag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to untag the feature with:
      | feature | Sign up |
      | tag     | urgent  |
    Then it fails because the project is archived
