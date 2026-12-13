Feature: Describe a feature
  People allowed to write in a project describe its draft features.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"

  Scenario: Describing a feature
    Given I am signed in as Alice
    When I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    Then the answer contains:
      | description | Visitors create their own account |

  Scenario: Only draft features can be described
    Given the feature "Sign up" is live
    And I am signed in as Alice
    When I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot describe features
    Given I am signed in as Bob
    When I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    Then it fails because the project is archived
